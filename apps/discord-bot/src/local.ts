import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';

const APP_DATA = join(homedir(), 'Library/Application Support/com.user.english-trainer');
const BINARIES =
  process.env.EVA_BINARIES ||
  ['diena', 'English Trainer']
    .map((name) => `/Applications/${name}.app/Contents/Resources/binaries`)
    .find((path) => existsSync(path)) ||
  '';
const WHISPER_PORT = 4193;
const REPLY_LIMIT_MS = 30_000;

export class Voice {
  #process: ChildProcess;
  #data = Buffer.alloc(0);
  #wake?: () => void;
  #isOver = false;
  #queue: Promise<unknown>;

  constructor() {
    const models = join(APP_DATA, 'voice-models');
    const model = existsSync(models)
      ? readdirSync(models).find((name) => existsSync(join(models, name, 'tts.json')))
      : undefined;
    if (!model) throw new Error('the voice model of the app is not installed');
    this.#process = spawn(join(BINARIES, 'natural-voice/speech'), [join(models, model)], {
      stdio: ['pipe', 'pipe', 'ignore'],
    });
    this.#process.stdin?.on('error', () => undefined);
    this.#process.stdout?.on('data', (chunk: Buffer) => {
      this.#data = Buffer.concat([this.#data, chunk]);
      this.#wake?.();
    });
    const end = () => {
      this.#isOver = true;
      this.#wake?.();
    };
    this.#process.on('error', end);
    this.#process.on('exit', end);
    this.#queue = this.#read(4);
    this.#queue.catch(() => undefined);
  }

  say(text: string): Promise<Buffer> {
    const next = this.#queue.then(async () => {
      const words = Buffer.from(text.slice(0, 1000));
      const head = Buffer.alloc(12);
      head.writeUInt32LE(words.length, 0);
      head.writeUInt32LE(0, 4);
      head.writeFloatLE(1, 8);
      this.#process.stdin?.write(Buffer.concat([head, words]));
      const size = (await this.#read(4)).readUInt32LE(0);
      return await this.#read(size);
    });
    this.#queue = next.catch(() => undefined);
    return next;
  }

  close() {
    this.#process.kill();
  }

  async #read(size: number): Promise<Buffer> {
    while (this.#data.length < size) {
      if (this.#isOver) throw new Error('the local voice stopped');
      await new Promise<void>((resolve) => {
        this.#wake = resolve;
      });
    }
    const part = this.#data.subarray(0, size);
    this.#data = this.#data.subarray(size);
    return part;
  }
}

export class LocalBrain {
  #whisper: ChildProcess;
  #apple: ChildProcess;
  #id = 0;
  #waiting = new Map<
    number,
    { text: string; done: (text: string) => void; fail: (e: Error) => void }
  >();

  constructor() {
    const model = join(APP_DATA, 'models/ggml-small.en.bin');
    this.#whisper = spawn(
      'whisper-server',
      ['-m', model, '--host', '127.0.0.1', '--port', String(WHISPER_PORT), '-l', 'en', '-nt'],
      { stdio: 'ignore' },
    );
    this.#whisper.on('error', (error) => console.warn('Whisper:', error.message));
    this.#apple = spawn(join(BINARIES, 'apple-conversation'), {
      stdio: ['pipe', 'pipe', 'ignore'],
    });
    this.#apple.stdin?.on('error', () => undefined);
    this.#apple.on('error', (error) => this.#failAll(error));
    this.#apple.on('exit', () => this.#failAll(new Error('the Apple model stopped')));
    if (this.#apple.stdout) {
      createInterface({ input: this.#apple.stdout }).on('line', (line) => this.#receive(line));
    }
  }

  async transcribe(wav: Buffer): Promise<string> {
    const deadline = Date.now() + REPLY_LIMIT_MS;
    while (true) {
      const form = new FormData();
      form.set('file', new Blob([new Uint8Array(wav)], { type: 'audio/wav' }), 'answer.wav');
      form.set('response_format', 'json');
      try {
        const response = await fetch(`http://127.0.0.1:${WHISPER_PORT}/inference`, {
          method: 'POST',
          body: form,
        });
        if (response.ok) return String((await response.json()).text ?? '').trim();
      } catch (error) {
        if (Date.now() > deadline) throw error;
      }
      if (Date.now() > deadline) throw new Error('Whisper did not answer');
      await new Promise((resolve) => setTimeout(resolve, 300));
    }
  }

  reply(instructions: string, prompt: string): Promise<string> {
    this.#id += 1;
    const id = this.#id;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => this.#settle(id)?.fail(new Error('no reply')), REPLY_LIMIT_MS);
      this.#waiting.set(id, {
        text: '',
        done: (text) => {
          clearTimeout(timer);
          resolve(text);
        },
        fail: (error) => {
          clearTimeout(timer);
          reject(error);
        },
      });
      this.#apple.stdin?.write(`${JSON.stringify({ id, instructions, prompt })}\n`);
    });
  }

  close() {
    this.#whisper.kill();
    this.#apple.kill();
  }

  #settle(id: number) {
    const waiting = this.#waiting.get(id);
    this.#waiting.delete(id);
    return waiting;
  }

  #failAll(error: Error) {
    for (const id of [...this.#waiting.keys()]) this.#settle(id)?.fail(error);
  }

  #receive(line: string) {
    const event = JSON.parse(line);
    const waiting = this.#waiting.get(event.id);
    if (!waiting) return;
    if (event.type === 'delta') waiting.text += event.text;
    if (event.type === 'done') this.#settle(event.id)?.done(waiting.text.trim());
    if (event.type === 'error') this.#settle(event.id)?.fail(new Error(event.message));
  }
}
