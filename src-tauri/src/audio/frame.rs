pub const AUDIO_FRAME_BYTES: usize = 48;

#[derive(Debug, Clone, Copy, Default)]
pub struct AudioFrame {
    pub seq: u32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub beat: f32,
    pub rms: f32,
    pub spectrum: [u8; 16],
    pub capturing: bool,
    pub beat_flag: bool,
}

impl AudioFrame {
    pub fn pack(&self) -> [u8; AUDIO_FRAME_BYTES] {
        let mut buf = [0u8; AUDIO_FRAME_BYTES];
        buf[0..4].copy_from_slice(&self.seq.to_le_bytes());
        buf[4..8].copy_from_slice(&self.bass.to_le_bytes());
        buf[8..12].copy_from_slice(&self.mid.to_le_bytes());
        buf[12..16].copy_from_slice(&self.treble.to_le_bytes());
        buf[16..20].copy_from_slice(&self.beat.to_le_bytes());
        buf[20..24].copy_from_slice(&self.rms.to_le_bytes());
        buf[24..40].copy_from_slice(&self.spectrum);
        buf[40] = u8::from(self.capturing);
        buf[41] = u8::from(self.beat_flag);
        buf
    }
}