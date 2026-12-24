import WebSocket from 'ws';
import { isLimit } from './limit.ts';
import { saveFact } from './memory.ts';
import { hello } from './persona.ts';
import { NOTE_TOOL, REMEMBER_TOOL, setup } from './setup.ts';
import type { Conversation, Handlers, Talk } from './talk.ts';

const URL =
  process.env.GEMINI_LIVE_URL ??
  'wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent';
const MAX_RETRIES = 3;

type ToolCall = { id: string; name: string; args?: Record<string, unknown> };
type Transcription = { text?: string };
type ServerMessage = {
  setupComplete?: object;
  goAway?: object;
  sessionResumptionUpdate?: { resumable?: boolean; newHandle?: string };
  toolCall?: { functionCalls?: ToolCall[] };
  serverContent?: {
    inputTranscription?: Transcription;
    outputTranscription?: Transcription;
    interrupted?: boolean;
    turnComplete?: boolean;
    modelTurn?: { parts?: { inlineData?: { data?: string } }[] };
  };
};

export class Live implements Conversation {
  #talk: Talk;
  #handlers: Handlers;
  #lastError = '';
  #socket?: WebSocket;
  #isReady = false;
  #isClosed = false;
  #hasGreeted = false;
  #shouldMove = false;
  #retries = 0;
  #handle?: string;
  #retryTimer?: NodeJS.Timeout;

  constructor(talk: Talk, handlers: Handlers) {
    this.#talk = talk;
    this.#handlers = handlers;
    this.#connect();
  }

  hear(mono16k: Buffer) {
    this.#send({
      realtimeInput: {
        audio: { data: mono16k.toString('base64'), mimeType: 'audio/pcm;rate=16000' },
      },
    });
  }

  close() {
    this.#isClosed = true;
    clearTimeout(this.#retryTimer);
    this.#socket?.close(1000);
  }

  #send(message: unknown) {
    if (this.#isReady && this.#socket?.readyState === WebSocket.OPEN) {
      this.#socket.send(JSON.stringify(message));
    }
  }

  #connect() {
    const socket = new WebSocket(URL, {
      headers: { 'x-goog-api-key': process.env.GEMINI_API_KEY ?? '' },
    });
    this.#socket = socket;
    socket.on('open', () => {
      socket.send(JSON.stringify(setup(this.#talk.mode, this.#handle)));
    });
    socket.on('message', (data) => this.#receive(JSON.parse(data.toString())));
    socket.on('error', (error) => {
      this.#lastError = error.message;
    });
    socket.on('close', (code, reason) =>
      this.#reconnect(code, reason.toString() || this.#lastError),
    );
  }

  #reconnect(code: number, reason: string) {
    this.#isReady = false;
    if (this.#isClosed) return;
    console.warn(`Gemini closed the connection: ${code} ${reason}`);
    if (this.#shouldMove) {
      this.#shouldMove = false;
      this.#connect();
      return;
    }
    if (!this.#hasGreeted || isLimit(reason) || this.#retries >= MAX_RETRIES) {
      this.#isClosed = true;
      this.#handlers.onFailure(reason || `connection closed (${code})`);
      return;
    }
    this.#retries += 1;
    if (this.#retries === MAX_RETRIES) this.#handle = undefined;
    this.#retryTimer = setTimeout(() => this.#connect(), 1000 * this.#retries);
  }

  #receive(message: ServerMessage) {
    if (message.setupComplete) {
      this.#isReady = true;
      if (!this.#hasGreeted) this.#send({ realtimeInput: { text: hello(this.#talk.mode) } });
      this.#hasGreeted = true;
    }
    const resumption = message.sessionResumptionUpdate;
    if (resumption?.resumable && resumption.newHandle) this.#handle = resumption.newHandle;
    if (message.goAway) this.#shouldMove = true;
    if (message.toolCall?.functionCalls) this.#runTools(message.toolCall.functionCalls);
    const content = message.serverContent;
    if (!content) return;
    this.#talk.add('learner', content.inputTranscription?.text);
    this.#talk.add('eva', content.outputTranscription?.text);
    if (content.interrupted) this.#handlers.onInterrupted();
    for (const part of content.modelTurn?.parts ?? []) {
      if (part.inlineData?.data)
        this.#handlers.onAudio(Buffer.from(part.inlineData.data, 'base64'));
    }
    if (!content.turnComplete) return;
    this.#retries = 0;
    this.#handlers.onTurnEnd();
    if (this.#shouldMove) this.#socket?.close(1000);
  }

  #runTools(calls: ToolCall[]) {
    for (const { name, args } of calls) {
      if (name === NOTE_TOOL) this.#talk.note(args);
      if (name === REMEMBER_TOOL && args?.fact) saveFact(String(args.fact));
    }
    this.#send({
      toolResponse: {
        functionResponses: calls.map(({ id, name }) => ({
          id,
          name,
          response: { result: 'saved' },
          scheduling: 'SILENT',
        })),
      },
    });
  }
}
