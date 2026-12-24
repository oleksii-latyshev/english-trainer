import { hello } from './persona.ts';
import type { Talk } from './talk.ts';

const ENDPOINT =
  process.env.GEMINI_API_URL ??
  'https://generativelanguage.googleapis.com/v1beta/models/gemini-3.5-flash-lite:generateContent';
const LIMIT_MS = 15_000;
const HISTORY = 24;

const string = { type: 'string' };
const SCHEMA = {
  type: 'object',
  properties: {
    heard: {
      ...string,
      description:
        'What they said, word for word, with every mistake kept. Empty without a recording.',
    },
    reply: { ...string, description: "Eva's next words." },
    notes: {
      type: 'array',
      maxItems: 1,
      items: {
        type: 'object',
        properties: {
          said: string,
          better: string,
          why: string,
          outcome: { type: 'string', enum: ['self_fixed', 'repeated', 'not_fixed', 'not_raised'] },
        },
        required: ['said', 'better', 'why', 'outcome'],
      },
      description: 'One clear mistake worth learning from, or nothing.',
    },
    facts: {
      type: 'array',
      maxItems: 1,
      items: string,
      description: 'One new lasting fact about them, or nothing. No secrets.',
    },
  },
  required: ['heard', 'reply', 'notes', 'facts'],
};

type Reply = {
  heard: string;
  reply: string;
  notes: Record<string, unknown>[];
  facts: string[];
};

type Content = { role: 'user' | 'model'; parts: Record<string, unknown>[] };

export async function generate<Result>(request: {
  instructions: string;
  contents: Content[];
  schema: object;
}): Promise<Result> {
  const response = await fetch(ENDPOINT, {
    method: 'POST',
    headers: {
      'content-type': 'application/json',
      'x-goog-api-key': process.env.GEMINI_API_KEY ?? '',
    },
    body: JSON.stringify({
      systemInstruction: { parts: [{ text: request.instructions }] },
      contents: request.contents,
      generationConfig: {
        responseMimeType: 'application/json',
        responseJsonSchema: request.schema,
        thinkingConfig: { thinkingLevel: 'minimal' },
      },
    }),
    signal: AbortSignal.timeout(LIMIT_MS),
  });
  const body = await response.json();
  if (!response.ok) throw new Error(`${response.status} ${body?.error?.message ?? ''}`.trim());
  const parts: { text?: string }[] = body.candidates?.[0]?.content?.parts ?? [];
  return JSON.parse(parts.map((part) => part.text ?? '').join('') || '{}');
}

export async function askGemini(talk: Talk, instructions: string, wav?: Buffer): Promise<Reply> {
  const turn = wav
    ? [{ inlineData: { mimeType: 'audio/wav', data: wav.toString('base64') } }]
    : [{ text: hello(talk.mode) }];
  const history: Content[] = talk.lines.slice(-HISTORY).map(({ who, text }) => ({
    role: who === 'eva' ? 'model' : 'user',
    parts: [{ text }],
  }));
  const opening: Content[] =
    history[0]?.role === 'model' ? [{ role: 'user', parts: [{ text: 'Hi.' }] }] : [];
  const reply = await generate<Partial<Reply>>({
    instructions,
    contents: [...opening, ...history, { role: 'user', parts: turn }],
    schema: SCHEMA,
  });
  if (!reply.reply) throw new Error('empty reply');
  return { heard: '', notes: [], facts: [], ...reply, reply: reply.reply };
}
