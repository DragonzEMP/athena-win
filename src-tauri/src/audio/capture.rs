use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, SupportedStreamConfig};
use parking_lot::Mutex;
use rtrb::RingBuffer;

use super::AudioStatus;

pub const RING_CAPACITY: usize = 32768;

pub struct AudioShared {
    pub sample_rate: AtomicU32,
    pub capturing: AtomicBool,
    pub device_name: Mutex<String>,
    pub error: Mutex<Option<String>>,
}

impl AudioShared {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            sample_rate: AtomicU32::new(48_000),
            capturing: AtomicBool::new(false),
            device_name: Mutex::new(String::new()),
            error: Mutex::new(None),
        })
    }

    pub fn status(&self) -> AudioStatus {
        AudioStatus {
            capturing: self.capturing.load(Ordering::Relaxed),
            device_name: self.device_name.lock().clone(),
            sample_rate: self.sample_rate.load(Ordering::Relaxed),
            error: self.error.lock().clone(),
        }
    }
}

struct LiveCapture {
    _stream: Stream,
}

pub struct CaptureService {
    shared: Arc<AudioShared>,
    consumer: Mutex<Option<rtrb::Consumer<f32>>>,
    _live: Mutex<Option<LiveCapture>>,
}

impl CaptureService {
    pub fn start(shared: Arc<AudioShared>) -> Arc<Self> {
        let service = Arc::new(Self {
            shared: shared.clone(),
            consumer: Mutex::new(None),
            _live: Mutex::new(None),
        });
        service.reopen();
        let weak = Arc::downgrade(&service);
        let shared_watch = shared.clone();
        thread::Builder::new()
            .name("athena-capture-watch".into())
            .spawn(move || {
                loop {
                    thread::sleep(Duration::from_secs(2));
                    if shared_watch.error.lock().is_some() {
                        if let Some(svc) = weak.upgrade() {
                            svc.reopen();
                        }
                    }
                }
            })
            .ok();
        service
    }

    pub fn pop_sample(&self) -> Option<f32> {
        self.consumer.lock().as_mut()?.pop().ok()
    }

    /// Prevent ring overruns from stalling capture when FFT briefly lags.
    pub fn discard_backlog(&self, max_queued: usize) {
        if let Some(consumer) = self.consumer.lock().as_mut() {
            while consumer.slots() > max_queued {
                let _ = consumer.pop();
            }
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.shared.sample_rate.load(Ordering::Relaxed)
    }

    fn reopen(&self) {
        match open_loopback(self.shared.clone()) {
            Ok((live, consumer)) => {
                *self.consumer.lock() = Some(consumer);
                *self._live.lock() = Some(live);
                *self.shared.error.lock() = None;
                self.shared.capturing.store(true, Ordering::Relaxed);
            }
            Err(e) => {
                *self.shared.error.lock() = Some(e);
                self.shared.capturing.store(false, Ordering::Relaxed);
            }
        }
    }
}

fn open_loopback(shared: Arc<AudioShared>) -> Result<(LiveCapture, rtrb::Consumer<f32>), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no default output device".to_string())?;
    let device_name = format!("{device}");
    let supported = device
        .default_output_config()
        .map_err(|e| format!("output config: {e}"))?;
    let sample_rate = supported.sample_rate();
    shared.sample_rate.store(sample_rate, Ordering::Relaxed);
    *shared.device_name.lock() = device_name;

    let (producer, consumer) = RingBuffer::<f32>::new(RING_CAPACITY);

    let shared_err = shared.clone();
    let err_fn = move |err: cpal::Error| {
        *shared_err.error.lock() = Some(err.to_string());
        shared_err.capturing.store(false, Ordering::Relaxed);
    };

    let stream = build_stream(&device, supported, producer, err_fn)?;
    stream
        .play()
        .map_err(|e| format!("stream play: {e}"))?;

    Ok((LiveCapture { _stream: stream }, consumer))
}

fn build_stream(
    device: &cpal::Device,
    supported: SupportedStreamConfig,
    producer: rtrb::Producer<f32>,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream, String> {
    let sample_format = supported.sample_format();
    let channels = supported.channels().max(1) as usize;
    let config = supported.config();

    match sample_format {
        SampleFormat::F32 => stream_f32(device, config, producer, channels, err_fn),
        SampleFormat::I16 => stream_i16(device, config, producer, channels, err_fn),
        SampleFormat::I32 => stream_i32(device, config, producer, channels, err_fn),
        other => Err(format!("unsupported sample format {other:?}")),
    }
}

fn stream_f32(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut producer: rtrb::Producer<f32>,
    channels: usize,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream, String> {
    device
        .build_input_stream(
            config,
            move |data: &[f32], _| {
                push_mono_samples(data, channels, &mut producer, |s| *s);
            },
            err_fn,
            None,
        )
        .map_err(|e| format!("build stream: {e}"))
}

fn stream_i16(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut producer: rtrb::Producer<f32>,
    channels: usize,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream, String> {
    device
        .build_input_stream(
            config,
            move |data: &[i16], _| {
                push_mono_samples(data, channels, &mut producer, |s| *s as f32 / i16::MAX as f32);
            },
            err_fn,
            None,
        )
        .map_err(|e| format!("build stream: {e}"))
}

fn stream_i32(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut producer: rtrb::Producer<f32>,
    channels: usize,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream, String> {
    device
        .build_input_stream(
            config,
            move |data: &[i32], _| {
                push_mono_samples(data, channels, &mut producer, |s| *s as f32 / i32::MAX as f32);
            },
            err_fn,
            None,
        )
        .map_err(|e| format!("build stream: {e}"))
}

fn push_mono_samples<T, F>(data: &[T], channels: usize, producer: &mut rtrb::Producer<f32>, map: F)
where
    F: Fn(&T) -> f32,
{
    let channels = channels.max(1);
    let frames = data.len() / channels;
    for frame in 0..frames {
        let mut mono = 0.0f32;
        for ch in 0..channels {
            let idx = frame * channels + ch;
            if idx < data.len() {
                mono += map(&data[idx]);
            }
        }
        mono /= channels as f32;
        let _ = producer.push(mono);
    }
}