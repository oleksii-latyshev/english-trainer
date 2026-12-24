import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { mkdtempSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { PassThrough } from 'node:stream';
import OpusScript from 'opusscript';
import { WebSocketServer } from 'ws';

process.env.FRIEND_DATA = mkdtempSync(join(tmpdir(), 'discord-bot-'));
process.env.GEMINI_LIVE_URL = 'ws://localhost:4184';
process.env.GEMINI_API_URL = 'http://localhost:4185';
process.env.GEMINI_API_KEY = 'fake';
const { ToDiscord, wavTo24k } = await import('./audio.ts');
const { Call } = await import('./call.ts');
const { isLiveResting } = await import('./limit.ts');
const { Voice } = await import('./local.ts');

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
async function until(isDone: () => boolean, what: string) {
  const start = Date.now();
  while (!isDone()) {
    assert.ok(Date.now() - start < 25_000, `timed out: ${what}`);
    await wait(50);
  }
  console.warn(`${what}: ${((Date.now() - start) / 1000).toFixed(1)} s`);
}

const live = new WebSocketServer({ port: 4184 });
live.on('connection', (socket) => {
  socket.on('message', (raw) => {
    if (!JSON.parse(raw.toString()).setup) return;
    socket.send(JSON.stringify({ setupComplete: {} }));
    socket.send(
      JSON.stringify({
        serverContent: { outputTranscription: { text: 'Hi! ' }, turnComplete: true },
      }),
    );
    setTimeout(() => socket.close(1011, 'You exceeded your current quota'), 500);
  });
});
let isApiDown = false;
let sentAudio = 0;
const api = createServer(async (request, response) => {
  let body = '';
  for await (const chunk of request) body += chunk;
  const turn = JSON.parse(body).contents.at(-1).parts[0];
  sentAudio = Buffer.from(turn.inlineData?.data ?? '', 'base64').length;
  const reply = {
    heard: 'I have went home yesterday.',
    reply: 'Nice! What did you do there?',
    notes: [{ said: 'I have went', better: 'I went', why: 'Finished.', outcome: 'not_raised' }],
    facts: [],
  };
  response.statusCode = isApiDown ? 429 : 200;
  response.end(
    JSON.stringify(
      isApiDown
        ? { error: { message: 'quota' } }
        : { candidates: [{ content: { parts: [{ text: JSON.stringify(reply) }] } }] },
    ),
  );
}).listen(4185);

let packets = new PassThrough({ objectMode: true });
const receiver = {
  subscribe: () => {
    packets = new PassThrough({ objectMode: true });
    return packets;
  },
};
const connection = Object.assign(new EventEmitter(), { receiver, subscribe: () => undefined });
const failures: string[] = [];
const call = new Call(connection as never, 'owner', 'teacher', (reason) => failures.push(reason));
const evaSaid = () => call.talk.lines.filter((line) => line.who === 'eva').map((line) => line.text);
const isSpeaking = () => call.player.state.status !== 'idle';

await until(() => evaSaid().join('').includes('simple one'), 'switched after the limit');
assert.ok(isLiveResting(), 'Live rests after the limit');
await until(isSpeaking, 'Eva says that she switched');

const learner = new Voice();
const wav = await learner.say('I have been working on a new feature since Monday.');
learner.close();
const encoder = new OpusScript(48_000, 2, OpusScript.Application.AUDIO);
const speech = new ToDiscord().convert(wavTo24k(wav));
async function speak() {
  const start = Date.now();
  for (let at = 0; at + 3840 <= speech.length; at += 3840) {
    packets.write(Buffer.from(encoder.encode(speech.subarray(at, at + 3840), 960)));
    await wait(Math.max(0, start + at / 192 - Date.now()));
  }
}
await speak();
await until(() => evaSaid().join('').includes('What did you do'), 'reply through the Gemini API');
assert.ok(sentAudio > 60_000, `the recording was sent: ${sentAudio} bytes`);
assert.equal(call.talk.notes.length, 1);
await until(isSpeaking, 'Eva speaks the reply');

isApiDown = true;
const before = call.talk.lines.length;
await speak();
await until(() => call.talk.lines.length >= before + 2, 'reply from this Mac only');
console.warn(call.talk.lines.slice(before).map((line) => `${line.who}: ${line.text}`));
assert.match(call.talk.lines[before]?.text ?? '', /feature since Monday/i);
await until(isSpeaking, 'Eva speaks it');
assert.deepEqual(failures, []);
call.end();
live.close();
api.close();
console.warn('All local checks passed');
process.exit(0);
