export const AUDIO_FRAME_BYTES = 48;

export interface AudioFrame {
  seq: number;
  bass: number;
  mid: number;
  treble: number;
  beat: number;
  rms: number;
  spectrum: number[];
  capturing: boolean;
  beatFlag: boolean;
}

export interface AudioStatus {
  capturing: boolean;
  deviceName: string;
  sampleRate: number;
  error: string | null;
}