mod bands;
mod beat;
mod capture;
mod fft;
mod frame;
mod publisher;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use capture::{AudioShared, CaptureService};
use frame::AudioFrame;
use parking_lot::Mutex;
use publisher::FramePublisher;
use serde::Serialize;
use tauri::AppHandle;
use tauri::ipc::Channel;

use bands::{BandEnergies, FFT_SIZE};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStatus {
    pub capturing: bool,
    pub device_name: String,
    pub sample_rate: u32,
    pub error: Option<String>,
}

pub struct AudioEngine {
    shared: Arc<AudioShared>,
    _capture: Arc<CaptureService>,
    publisher: Arc<FramePublisher>,
    latest: Mutex<AudioFrame>,
}

impl AudioEngine {
    pub fn start(app: AppHandle) -> Arc<Self> {
        let shared = AudioShared::new();
        let capture = CaptureService::start(shared.clone());
        let publisher = Arc::new(FramePublisher::new());
        let engine = Arc::new(Self {
            shared: shared.clone(),
            _capture: capture.clone(),
            publisher: publisher.clone(),
            latest: Mutex::new(AudioFrame::default()),
        });

        let engine_bg = engine.clone();
        thread::Builder::new()
            .name("athena-fft".into())
            .spawn(move || analysis_loop(app, engine_bg, capture))
            .expect("spawn fft thread");

        engine
    }

    pub fn status(&self) -> AudioStatus {
        self.shared.status()
    }

    pub fn subscribe(&self, label: String, channel: Channel) {
        self.publisher.subscribe(label, channel);
    }

    pub fn unsubscribe(&self, label: &str) {
        self.publisher.unsubscribe(label);
    }

    pub fn latest_frame(&self) -> AudioFrame {
        *self.latest.lock()
    }
}

fn analysis_loop(_app: AppHandle, engine: Arc<AudioEngine>, capture: Arc<CaptureService>) {
    let mut fft = fft::FftEngine::new();
    let mut bands = BandEnergies::new();
    let mut beat = beat::BeatDetector::new(48_000);
    let mut sample_buf = Vec::with_capacity(FFT_SIZE * 2);
    let seq = AtomicU32::new(0);
    let mut last_tick = Instant::now();

    loop {
        capture.discard_backlog(capture::RING_CAPACITY / 2);
        while let Some(s) = capture.pop_sample() {
            sample_buf.push(s);
            if sample_buf.len() > FFT_SIZE * 4 {
                sample_buf.drain(0..sample_buf.len() - FFT_SIZE * 2);
            }
        }

        let sample_rate = capture.sample_rate().max(1);
        beat.set_sample_rate(sample_rate);
        let hop = (sample_rate as f32 / 60.0).round() as usize;
        let frame_ms = Duration::from_secs_f64(1.0 / 60.0);
        if last_tick.elapsed() < frame_ms || sample_buf.len() < FFT_SIZE {
            thread::sleep(Duration::from_millis(2));
            continue;
        }
        last_tick = Instant::now();

        let start = sample_buf.len().saturating_sub(FFT_SIZE);
        let mut window = [0.0f32; FFT_SIZE];
        window.copy_from_slice(&sample_buf[start..start + FFT_SIZE]);
        if hop > 0 && sample_buf.len() > hop {
            sample_buf.drain(0..hop.min(sample_buf.len() - FFT_SIZE));
        }

        let mags = fft.magnitudes(&window);
        let (bass, mid, treble, rms, spectrum) =
            bands.process(&mags, sample_rate as f32);
        let bass_energy = mags
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                let f = *i as f32 * sample_rate as f32 / FFT_SIZE as f32;
                (20.0..150.0).contains(&f)
            })
            .map(|(_, m)| m * m)
            .sum::<f32>();
        let (beat_level, beat_flag) = beat.process(bass_energy.sqrt());

        let frame = AudioFrame {
            seq: seq.fetch_add(1, Ordering::Relaxed),
            bass,
            mid,
            treble,
            beat: beat_level,
            rms,
            spectrum,
            capturing: engine.shared.capturing.load(Ordering::Relaxed),
            beat_flag,
        };
        *engine.latest.lock() = frame;
        engine.publisher.publish(&frame);
    }
}