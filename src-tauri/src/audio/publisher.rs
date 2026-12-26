use std::collections::HashMap;

use parking_lot::Mutex;
use tauri::ipc::{Channel, InvokeResponseBody};

use super::frame::AudioFrame;

pub struct FramePublisher {
    subscribers: Mutex<HashMap<String, Channel>>,
}

impl FramePublisher {
    pub fn new() -> Self {
        Self {
            subscribers: Mutex::new(HashMap::new()),
        }
    }

    pub fn subscribe(&self, label: String, channel: Channel) {
        self.subscribers.lock().insert(label, channel);
    }

    pub fn unsubscribe(&self, label: &str) {
        self.subscribers.lock().remove(label);
    }

    pub fn publish(&self, frame: &AudioFrame) {
        let bytes = frame.pack().to_vec();
        let targets: Vec<(String, Channel)> = {
            let subs = self.subscribers.lock();
            subs.iter()
                .map(|(label, channel)| (label.clone(), channel.clone()))
                .collect()
        };

        let mut dead = Vec::new();
        for (label, channel) in targets {
            let body = InvokeResponseBody::Raw(bytes.clone());
            if channel.send(body).is_err() {
                eprintln!("[athena:audio] channel send failed for window {label}");
                dead.push(label);
            }
        }

        if !dead.is_empty() {
            let mut subs = self.subscribers.lock();
            for label in dead {
                subs.remove(&label);
            }
        }
    }
}