import { loudness, toWav, wavTo24k } from './audio.ts';
import { askGemini } from './gemini.ts';
import { LocalBrain, Voice } from './local.ts';
import { saveFact } from './memory.ts';
import { hello, instructions } from './persona.ts';
import { PAUSE_MS } from './setup.ts';
import type { Conversation, Handlers, Talk } from './talk.ts';

const LOUD = 250;
const CHUNK_MS = 100;
const MIN_SPEECH_MS = 300;
const MAX_TURN_MS = 120_000;
const GEMINI_REST_MS = 60_000;
const SWITCHED = "My live line ran out, so I'm on the simple one now. Go on, I'm listening.";
const SPOKEN =
  'Your reply is read aloud by an English-only voice: plain English text, no Russian, no lists.';

const SIMPLE_FRIEND = `You are Eva, a friendly voice companion. Reply to the learner's last line in one or two short, simple English sentences, then ask one short question about what they said. Never correct their English and never comment on it. ${SPOKEN} Write Eva's next words only.`;

export class Backup implements Conversation {
  #talk: Talk;
  #handlers: Handlers;
  #voice = new Voice();
  #brain?: LocalBrain;
  #turn: Buffer[] = [];
  #loudMs = 0;
  #quietMs = 0;
  #speech = 0;
  #geminiRestsUntil = 0;
  #isClosed = false;

  constructor(talk: Talk, handlers: Handlers) {
    this.#talk = talk;
    this.#handlers = handlers;
    if (talk.lines.length > 0) this.#run((speech) => this.#say(SWITCHED, speech));
    else this.#run((speech) => this.#answer(undefined, speech));
  }

  hear(mono16k: Buffer) {
    const isLoud = loudness(mono16k) > LOUD;
    if (!isLoud && this.#turn.length === 0) return;
    this.#turn.push(mono16k);
    this.#quietMs = isLoud ? 0 : this.#quietMs + CHUNK_MS;
    if (isLoud) this.#loudMs += CHUNK_MS;
    if (isLoud && this.#loudMs === MIN_SPEECH_MS) {
      this.#speech += 1;
      this.#handlers.onInterrupted();
    }
    if (this.#quietMs < PAUSE_MS && this.#turn.length * CHUNK_MS < MAX_TURN_MS) return;
    const answer = Buffer.concat(this.#turn);
    const isSpeech = this.#loudMs >= MIN_SPEECH_MS;
    this.#turn = [];
    this.#loudMs = 0;
    this.#quietMs = 0;
    if (isSpeech) this.#run((speech) => this.#answer(toWav(answer), speech));
  }

  close() {
    this.#isClosed = true;
    this.#speech += 1;
    this.#voice.close();
    this.#brain?.close();
  }

  #run(step: (speech: number) => Promise<void>) {
    this.#speech += 1;
    step(this.#speech).catch((error: Error) => {
      if (!this.#isClosed) this.#handlers.onFailure(`backup: ${error.message}`);
    });
  }

  async #answer(wav: Buffer | undefined, speech: number) {
    const reply = (await this.#fromGemini(wav)) ?? (await this.#fromThisMac(wav));
    if (reply.heard) this.#talk.add('learner', `${reply.heard} `);
    if (reply.text) await this.#say(reply.text, speech);
  }

  async #fromGemini(wav?: Buffer) {
    if (Date.now() < this.#geminiRestsUntil) return undefined;
    try {
      const reply = await askGemini(
        this.#talk,
        `${instructions(this.#talk.mode)}\n\n${SPOKEN}`,
        wav,
      );
      for (const note of reply.notes) this.#talk.note(note);
      for (const fact of reply.facts) saveFact(fact);
      return { heard: reply.heard, text: reply.reply };
    } catch (error) {
      console.warn('Gemini API, using this Mac instead:', (error as Error).message);
      this.#geminiRestsUntil = Date.now() + GEMINI_REST_MS;
      return undefined;
    }
  }

  async #fromThisMac(wav?: Buffer) {
    this.#brain ??= new LocalBrain();
    const heard = wav ? await this.#brain.transcribe(wav) : '';
    if (wav && !heard) return { heard, text: '' };
    const said = this.#talk.lines
      .slice(-10)
      .map(({ who, text }) => `${who === 'eva' ? 'Eva' : 'Learner'}: ${text.trim()}`);
    const next = heard ? `Learner: ${heard}` : hello(this.#talk.mode);
    const text = await this.#brain.reply(SIMPLE_FRIEND, [...said, next].join('\n'));
    return { heard, text: text.replace(/^Eva:\s*/, '') };
  }

  async #say(text: string, speech: number) {
    if (speech !== this.#speech) return;
    this.#talk.add('eva', `${text} `);
    for (const sentence of text.match(/[^.!?]+[.!?]*\s*/g) ?? [text]) {
      if (!sentence.trim()) continue;
      const wav = await this.#voice.say(sentence.trim());
      if (speech !== this.#speech) return;
      this.#handlers.onAudio(wavTo24k(wav));
    }
    this.#handlers.onTurnEnd();
  }
}
