import { PassThrough } from 'node:stream';
import {
  type AudioPlayer,
  AudioPlayerStatus,
  createAudioPlayer,
  createAudioResource,
  EndBehaviorType,
  StreamType,
  type VoiceConnection,
} from '@discordjs/voice';
import OpusScript from 'opusscript';
import { ToDiscord, toGemini } from './audio.ts';
import { Backup } from './backup.ts';
import { isLimit, isLiveResting, restLive } from './limit.ts';
import { Live } from './live.ts';
import { type Conversation, type Handlers, type Mode, Talk } from './talk.ts';

const TICK_MS = 100;
const SILENCE = Buffer.alloc((16_000 * 2 * TICK_MS) / 1000);
const TAIL = Buffer.alloc((48_000 * 4 * 100) / 1000);
const PACKET_MS = 20;

export class Call {
  readonly talk: Talk;
  liveProblem = '';
  #conversation?: Conversation;
  readonly player: AudioPlayer = createAudioPlayer({ behaviors: { maxMissedFrames: 50 } });
  spokenMs = 0;
  #connection: VoiceConnection;
  #speakerId: string;
  #decoder = new OpusScript(48_000, 2, OpusScript.Application.AUDIO);
  #toDiscord = new ToDiscord();
  #heard: Buffer[] = [];
  #voice?: PassThrough;
  #ticker: NodeJS.Timeout;
  #isOver = false;
  #badPackets = 0;

  constructor(
    connection: VoiceConnection,
    speakerId: string,
    mode: Mode,
    onFailure: (reason: string) => void,
  ) {
    this.#connection = connection;
    this.#speakerId = speakerId;
    this.talk = new Talk(mode);
    const handlers: Handlers = {
      onAudio: (audio) => this.#say(audio),
      onInterrupted: () => this.#hush(),
      onTurnEnd: () => this.#voice?.write(TAIL),
      onFailure,
    };
    if (isLiveResting()) this.#switchToBackup(handlers, 'the Gemini Live limit was reached');
    else {
      this.#conversation = new Live(this.talk, {
        ...handlers,
        onFailure: (reason) => this.#switchToBackup(handlers, reason),
      });
    }
    connection.subscribe(this.player);
    this.player.on('error', (error) => console.warn('Playback:', error.message));
    this.player.on(AudioPlayerStatus.Idle, () => {
      this.#voice = undefined;
    });
    this.#listen();
    this.#ticker = setInterval(() => this.#flush(), TICK_MS);
  }

  end() {
    this.#isOver = true;
    clearInterval(this.#ticker);
    this.#hush();
    this.#conversation?.close();
    this.#decoder.delete();
    if (this.#badPackets > 0) console.warn(`Packets that could not be read: ${this.#badPackets}`);
  }

  #switchToBackup(handlers: Handlers, reason: string) {
    if (this.#isOver) return;
    this.liveProblem = reason;
    console.warn(`Gemini Live is not available (${reason}), using the backup conversation`);
    if (isLimit(reason)) restLive();
    this.#conversation?.close();
    this.#hush();
    try {
      this.#conversation = new Backup(this.talk, handlers);
    } catch (error) {
      handlers.onFailure(`${reason}; ${(error as Error).message}`);
    }
  }

  #listen() {
    const stream = this.#connection.receiver.subscribe(this.#speakerId, {
      end: { behavior: EndBehaviorType.Manual },
    });
    stream.on('data', (packet: Buffer) => this.#hear(packet));
    stream.on('error', () => {
      this.#badPackets += 1;
    });
    stream.on('close', () => {
      if (!this.#isOver) setImmediate(() => this.#isOver || this.#listen());
    });
  }

  #hear(packet: Buffer) {
    if (this.#isOver) return;
    try {
      this.#heard.push(toGemini(this.#decoder.decode(packet)));
      this.spokenMs += PACKET_MS;
    } catch {
      this.#badPackets += 1;
    }
  }

  #flush() {
    this.#conversation?.hear(this.#heard.length > 0 ? Buffer.concat(this.#heard) : SILENCE);
    this.#heard = [];
  }

  #say(mono24k: Buffer) {
    if (this.#isOver) return;
    if (!this.#voice) {
      this.#voice = new PassThrough({ highWaterMark: 1 << 20 });
      this.player.play(createAudioResource(this.#voice, { inputType: StreamType.Raw }));
    }
    this.#voice.write(this.#toDiscord.convert(mono24k));
  }

  #hush() {
    this.#voice = undefined;
    this.player.stop(true);
  }
}
