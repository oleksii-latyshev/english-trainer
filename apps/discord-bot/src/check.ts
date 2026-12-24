import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { PassThrough } from 'node:stream';
import OpusScript from 'opusscript';
import { type WebSocket, WebSocketServer } from 'ws';

const PORT = 4182;
process.env.FRIEND_DATA = mkdtempSync(join(tmpdir(), 'discord-bot-'));
process.env.GEMINI_LIVE_URL = `ws://localhost:${PORT}`;
process.env.GEMINI_API_KEY = 'fake';
const { Call } = await import('./call.ts');
const { summary } = await import('./summary.ts');
const { loadFacts } = await import('./memory.ts');

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const setups: { sessionResumption: { handle?: string } }[] = [];
const texts: string[] = [];
const replies: { functionResponses: unknown[] }[] = [];
let heard = Buffer.alloc(0);
let gemini: WebSocket | undefined;
const server = new WebSocketServer({ port: PORT });
server.on('connection', (socket) => {
  gemini = socket;
  socket.on('message', (raw) => {
    const message = JSON.parse(raw.toString());
    if (message.setup) {
      setups.push(message.setup);
      socket.send(JSON.stringify({ setupComplete: {} }));
      socket.send(
        JSON.stringify({ sessionResumptionUpdate: { resumable: true, newHandle: 'h1' } }),
      );
    }
    if (message.realtimeInput?.text) texts.push(message.realtimeInput.text);
    if (message.toolResponse) replies.push(message.toolResponse);
    if (message.realtimeInput?.audio) {
      heard = Buffer.concat([heard, Buffer.from(message.realtimeInput.audio.data, 'base64')]);
    }
  });
});
const push = (message: unknown) => gemini?.send(JSON.stringify(message));

const streams: PassThrough[] = [];
const receiver = {
  subscribe: () => {
    const stream = new PassThrough({ objectMode: true });
    streams.push(stream);
    return stream;
  },
};
const connection = Object.assign(new EventEmitter(), { receiver, subscribe: () => undefined });
const failures: string[] = [];
const call = new Call(connection as never, 'owner', 'friend', (reason) => failures.push(reason));
await wait(400);
assert.equal(texts.length, 1, 'greets once');
assert.ok(
  heard.length > 0 && heard.every((byte) => byte === 0),
  'silence flows while nobody speaks',
);

const encoder = new OpusScript(48_000, 2, OpusScript.Application.AUDIO);
const tone = (start: number) => {
  const pcm = Buffer.alloc(960 * 4);
  for (let index = 0; index < 960; index++) {
    const sample = Math.round(Math.sin(((start + index) * 2 * Math.PI * 440) / 48_000) * 8000);
    pcm.writeInt16LE(sample, index * 4);
    pcm.writeInt16LE(sample, index * 4 + 2);
  }
  return pcm;
};
const speak = async (packets: number) => {
  for (let index = 0; index < packets; index++) {
    streams.at(-1)?.write(Buffer.from(encoder.encode(tone(index * 960), 960)));
    await wait(20);
  }
  await wait(150);
};
heard = Buffer.alloc(0);
await speak(50);
let crossings = 0;
let loud = 0;
for (let index = 2; index < heard.length; index += 2) {
  const now = heard.readInt16LE(index);
  if (Math.abs(now) > 500) loud += 1;
  if (heard.readInt16LE(index - 2) < 0 && now >= 0 && Math.abs(now) + 1 > 0) crossings += 1;
}
assert.ok(loud > 12_000, `a second of speech arrives, loud samples: ${loud}`);
assert.ok(crossings > 400 && crossings < 480, `the pitch is kept, about 440 Hz: ${crossings}`);

streams.at(-1)?.destroy(new Error('decrypt'));
await wait(50);
assert.equal(streams.length, 2, 'subscribes again after a broken packet');

const audio = Buffer.alloc(24_000).toString('base64');
push({ serverContent: { inputTranscription: { text: 'I have went home' } } });
push({
  serverContent: {
    outputTranscription: { text: 'Nice!' },
    modelTurn: { parts: [{ inlineData: { data: audio } }] },
  },
});
await wait(100);
assert.notEqual(call.player.state.status, 'idle', 'Eva speaks');
push({ serverContent: { interrupted: true } });
await wait(50);
assert.equal(call.player.state.status, 'idle', 'Eva stops when interrupted');
push({ serverContent: { modelTurn: { parts: [{ inlineData: { data: audio } }] } } });
await wait(50);
assert.notEqual(call.player.state.status, 'idle', 'Eva speaks again after that');

push({
  toolCall: {
    functionCalls: [
      {
        id: '1',
        name: 'note_mistake',
        args: {
          said: 'I have went',
          better: 'I went',
          why: 'Finished time.',
          outcome: 'self_fixed',
        },
      },
      { id: '2', name: 'remember', args: { fact: 'Likes testing.' } },
    ],
  },
});
await wait(50);
assert.equal(replies[0]?.functionResponses.length, 2);
assert.deepEqual(loadFacts(), ['Likes testing.']);

push({ goAway: { timeLeft: '10s' } });
push({ serverContent: { turnComplete: true } });
await wait(400);
assert.equal(setups.length, 2, 'moves to a new connection');
assert.equal(setups[1]?.sessionResumption.handle, 'h1', 'resumes the same talk');
assert.equal(texts.length, 1, 'does not greet again');
gemini?.close(1011, 'dropped');
await wait(1500);
assert.equal(setups.length, 3, 'comes back after a drop');
assert.deepEqual(failures, []);

const text = summary({
  minutes: 2,
  spokenMinutes: 1,
  lines: call.talk.lines,
  notes: call.talk.notes,
});
assert.match(text, /4 words/);
assert.match(text, /fixed 1 yourself/);
assert.match(text, /\*\*I went\*\*/);
call.end();
server.close();
console.warn('All checks passed');
process.exit(0);
