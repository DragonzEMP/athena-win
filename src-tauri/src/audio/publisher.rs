use std::collections::HashMap;

use parking_lot::Mutex;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager};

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

    pub fn publish(&self, app: &AppHandle, frame: &AudioFrame) {
        let mut dead = Vec::new();
        {
            let subs = self.subscribers.lock();
            for (label, channel) in subs.iter() {
                let visible = app
                    .get_webview_window(label)
                    .map(|w| w.is_visible().unwrap_or(false))
                    .unwrap_or(false);
                if !visible {
                    continue;
                }
                let body = InvokeResponseBody::Raw(frame.pack().to_vec());
                if channel.send(body).is_err() {
                    dead.push(label.clone());
                }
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