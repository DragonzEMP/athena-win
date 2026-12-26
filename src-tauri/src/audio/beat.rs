pub struct BeatDetector {
    prev_bass_energy: f32,
    threshold: f32,
    refractory_samples: usize,
    cooldown: usize,
}

impl BeatDetector {
    pub fn new(sample_rate: u32) -> Self {
        let refractory_samples = (sample_rate as f32 * 0.2) as usize;
        Self {
            prev_bass_energy: 0.0,
            threshold: 0.15,
            refractory_samples,
            cooldown: 0,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        self.refractory_samples = (sample_rate as f32 * 0.2) as usize;
    }

    pub fn process(&mut self, bass_energy: f32) -> (f32, bool) {
        if self.cooldown > 0 {
            self.cooldown = self.cooldown.saturating_sub(1);
        }

        let flux = (bass_energy - self.prev_bass_energy).max(0.0);
        self.prev_bass_energy = bass_energy;
        self.threshold = self.threshold * 0.98 + flux * 0.02;

        let beat_strength = (flux / (self.threshold + 1e-4)).clamp(0.0, 1.0);
        let mut beat_flag = false;
        if self.cooldown == 0 && flux > self.threshold * 1.35 {
            beat_flag = true;
            self.cooldown = self.refractory_samples;
        }

        (beat_strength, beat_flag)
    }
}