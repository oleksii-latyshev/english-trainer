const FRAMES_PER_SAMPLE = 3;

export function toGemini(stereo48k: Buffer): Buffer {
  const count = Math.floor(stereo48k.length / 4 / FRAMES_PER_SAMPLE);
  const mono16k = Buffer.alloc(count * 2);
  for (let index = 0; index < count; index++) {
    let sum = 0;
    for (let channel = 0; channel < FRAMES_PER_SAMPLE * 2; channel++) {
      sum += stereo48k.readInt16LE(index * FRAMES_PER_SAMPLE * 4 + channel * 2);
    }
    mono16k.writeInt16LE(Math.round(sum / (FRAMES_PER_SAMPLE * 2)), index * 2);
  }
  return mono16k;
}

export class ToDiscord {
  #last = 0;

  convert(mono24k: Buffer): Buffer {
    const count = Math.floor(mono24k.length / 2);
    const stereo48k = Buffer.alloc(count * 8);
    for (let index = 0; index < count; index++) {
      const sample = mono24k.readInt16LE(index * 2);
      const between = Math.round((this.#last + sample) / 2);
      stereo48k.writeInt16LE(between, index * 8);
      stereo48k.writeInt16LE(between, index * 8 + 2);
      stereo48k.writeInt16LE(sample, index * 8 + 4);
      stereo48k.writeInt16LE(sample, index * 8 + 6);
      this.#last = sample;
    }
    return stereo48k;
  }
}

export function loudness(mono: Buffer): number {
  const count = Math.floor(mono.length / 2);
  let sum = 0;
  for (let index = 0; index < count; index++) sum += mono.readInt16LE(index * 2) ** 2;
  return count > 0 ? Math.sqrt(sum / count) : 0;
}

export function toWav(mono16k: Buffer): Buffer {
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + mono16k.length, 4);
  head.write('WAVEfmt ', 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(16_000, 24);
  head.writeUInt32LE(32_000, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write('data', 36);
  head.writeUInt32LE(mono16k.length, 40);
  return Buffer.concat([head, mono16k]);
}

export function wavTo24k(wav: Buffer): Buffer {
  const rate = wav.readUInt32LE(24);
  const pcm = wav.subarray(44);
  const last = Math.floor(pcm.length / 2) - 1;
  const count = Math.floor(((last + 1) * 24_000) / rate);
  const out = Buffer.alloc(count * 2);
  for (let index = 0; index < count; index++) {
    const place = (index * rate) / 24_000;
    const left = Math.min(last, Math.floor(place));
    const from = pcm.readInt16LE(left * 2);
    const to = pcm.readInt16LE(Math.min(last, left + 1) * 2);
    out.writeInt16LE(Math.round(from + (to - from) * (place - left)), index * 2);
  }
  return out;
}
