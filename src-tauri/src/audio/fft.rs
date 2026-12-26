use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::RealFftPlanner;
use realfft::RealToComplex;

use super::bands::FFT_SIZE;

pub struct FftEngine {
    r2c: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    scratch: Vec<Complex<f32>>,
    spectrum: Vec<Complex<f32>>,
}

impl FftEngine {
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let r2c = planner.plan_fft_forward(FFT_SIZE);
        let mut window = vec![0.0f32; FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            let x = i as f32 / (FFT_SIZE - 1) as f32;
            *w = 0.5 * (1.0 - (std::f32::consts::PI * 2.0 * x).cos());
        }
        Self {
            r2c,
            window,
            scratch: vec![Complex::new(0.0, 0.0); FFT_SIZE],
            spectrum: vec![Complex::new(0.0, 0.0); FFT_SIZE / 2 + 1],
        }
    }

    pub fn magnitudes(&mut self, samples: &[f32; FFT_SIZE]) -> Vec<f32> {
        let mut buffer = *samples;
        for (s, w) in buffer.iter_mut().zip(self.window.iter()) {
            *s *= *w;
        }
        if self
            .r2c
            .process_with_scratch(&mut buffer, &mut self.spectrum, &mut self.scratch)
            .is_err()
        {
            return vec![0.0; FFT_SIZE / 2];
        }
        let mut mags = vec![0.0f32; FFT_SIZE / 2];
        for (i, c) in self.spectrum.iter().enumerate().take(mags.len()) {
            mags[i] = c.norm() / FFT_SIZE as f32;
        }
        mags
    }
}