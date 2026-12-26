import { AUDIO_FRAME_BYTES, type AudioFrame } from "../types/audio";

function toArrayBuffer(data: ArrayBuffer | Uint8Array): ArrayBuffer {
  if (data instanceof ArrayBuffer) {
    return data;
  }
  return data.buffer.slice(
    data.byteOffset,
    data.byteOffset + data.byteLength,
  ) as ArrayBuffer;
}

export function decodeAudioFrame(data: ArrayBuffer | Uint8Array): AudioFrame | null {
  const buf = toArrayBuffer(data);
  if (buf.byteLength < AUDIO_FRAME_BYTES) {
    return null;
  }
  const view = new DataView(buf);
  let o = 0;
  const seq = view.getUint32(o, true);
  o += 4;
  const bass = view.getFloat32(o, true);
  o += 4;
  const mid = view.getFloat32(o, true);
  o += 4;
  const treble = view.getFloat32(o, true);
  o += 4;
  const beat = view.getFloat32(o, true);
  o += 4;
  const rms = view.getFloat32(o, true);
  o += 4;
  const spectrum: number[] = [];
  for (let i = 0; i < 16; i++) {
    spectrum.push(view.getUint8(o + i) / 255);
  }
  o += 16;
  const capturing = view.getUint8(o) === 1;
  o += 1;
  const beatFlag = view.getUint8(o) === 1;

  return { seq, bass, mid, treble, beat, rms, spectrum, capturing, beatFlag };
}