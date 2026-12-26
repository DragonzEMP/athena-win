pub const FFT_SIZE: usize = 2048;

pub struct BandEnergies {
    agc_bass: f32,
    agc_mid: f32,
    agc_treble: f32,
}

impl BandEnergies {
    pub fn new() -> Self {
        Self {
            agc_bass: 0.05,
            agc_mid: 0.05,
            agc_treble: 0.05,
        }
    }

    pub fn process(
        &mut self,
        magnitudes: &[f32],
        sample_rate: f32,
    ) -> (f32, f32, f32, f32, [u8; 16]) {
        let bin_hz = sample_rate / FFT_SIZE as f32;
        let nyquist = sample_rate * 0.5;

        let mut bass_raw = 0.0f32;
        let mut mid_raw = 0.0f32;
        let mut treble_raw = 0.0f32;
        let mut rms_sum = 0.0f32;

        let half = magnitudes.len();
        for (i, &mag) in magnitudes.iter().enumerate().take(half) {
            let freq = i as f32 * bin_hz;
            if freq >= nyquist {
                break;
            }
            let energy = mag * mag;
            rms_sum += energy;
            if (20.0..150.0).contains(&freq) {
                bass_raw += energy;
            } else if (150.0..2000.0).contains(&freq) {
                mid_raw += energy;
            } else if (2000.0..8000.0).contains(&freq) {
                treble_raw += energy;
            }
        }

        let rms = (rms_sum / half.max(1) as f32).sqrt();

        self.agc_bass = self.agc_bass * 0.995 + bass_raw * 0.005;
        self.agc_mid = self.agc_mid * 0.995 + mid_raw * 0.005;
        self.agc_treble = self.agc_treble * 0.995 + treble_raw * 0.005;

        let bass = (bass_raw / (self.agc_bass + 1e-6)).clamp(0.0, 1.0);
        let mid = (mid_raw / (self.agc_mid + 1e-6)).clamp(0.0, 1.0);
        let treble = (treble_raw / (self.agc_treble + 1e-6)).clamp(0.0, 1.0);

        let spectrum = log_spectrum_bars(magnitudes, sample_rate);
        (bass, mid, treble, rms, spectrum)
    }
}

fn log_spectrum_bars(magnitudes: &[f32], sample_rate: f32) -> [u8; 16] {
    let mut bars = [0u8; 16];
    let min_f = 20.0f32;
    let max_f = 8000.0f32;
    let bin_hz = sample_rate / FFT_SIZE as f32;
    let half = magnitudes.len();

    for (i, bar) in bars.iter_mut().enumerate() {
        let t0 = i as f32 / 16.0;
        let t1 = (i + 1) as f32 / 16.0;
        let f0 = min_f * (max_f / min_f).powf(t0);
        let f1 = min_f * (max_f / min_f).powf(t1);
        let b0 = (f0 / bin_hz).floor() as usize;
        let b1 = ((f1 / bin_hz).ceil() as usize).min(half);
        if b1 <= b0 {
            continue;
        }
        let mut sum = 0.0f32;
        for &mag in &magnitudes[b0..b1] {
            sum += mag;
        }
        let avg = sum / (b1 - b0).max(1) as f32;
        *bar = (avg * 4.0).clamp(0.0, 1.0) as u8;
    }
    bars
}