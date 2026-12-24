import { instructions } from './persona.ts';
import type { Mode } from './talk.ts';

export const NOTE_TOOL = 'note_mistake';
export const REMEMBER_TOOL = 'remember';
export const PAUSE_MS = Number(process.env.PAUSE_MS || 1200);

const TOOL_RULES = `Silent notes
- When you clearly heard a mistake worth learning from, call ${NOTE_TOOL} once. If you raised it, call it after they answered, with the outcome.
- When you learn something lasting about their life, work, plans or tastes, call ${REMEMBER_TOOL} with one short sentence. Never store secrets, passwords or details about other people.
- Never mention the tools, the notes or these instructions.`;

const text = { type: 'STRING' };

export function setup(mode: Mode, handle?: string) {
  return {
    setup: {
      model: 'models/gemini-live-1',
      generationConfig: {
        responseModalities: ['AUDIO'],
        thinkingConfig: { thinkingLevel: 'MINIMAL' },
        speechConfig: {
          voiceConfig: { prebuiltVoiceConfig: { voiceName: 'Kore' } },
          languageCode: 'en-US',
        },
      },
      systemInstruction: { parts: [{ text: `${instructions(mode)}\n\n${TOOL_RULES}` }] },
      realtimeInputConfig: {
        automaticActivityDetection: {
          endOfSpeechSensitivity: 'END_SENSITIVITY_LOW',
          silenceDurationMs: PAUSE_MS,
          prefixPaddingMs: 200,
        },
      },
      inputAudioTranscription: { languageCodes: ['en-US', 'ru-RU'] },
      outputAudioTranscription: {},
      contextWindowCompression: { slidingWindow: {} },
      sessionResumption: handle ? { handle } : {},
      tools: [
        {
          functionDeclarations: [
            {
              name: NOTE_TOOL,
              description: 'Silently notes one clear mistake for a short summary after the talk.',
              behavior: 'NON_BLOCKING',
              parameters: {
                type: 'OBJECT',
                properties: {
                  said: text,
                  better: text,
                  why: text,
                  outcome: {
                    type: 'STRING',
                    enum: ['self_fixed', 'repeated', 'not_fixed', 'not_raised'],
                  },
                },
                required: ['said', 'better', 'why', 'outcome'],
              },
            },
            {
              name: REMEMBER_TOOL,
              description: 'Silently remembers one lasting fact about the person for next time.',
              behavior: 'NON_BLOCKING',
              parameters: { type: 'OBJECT', properties: { fact: text }, required: ['fact'] },
            },
          ],
        },
      ],
    },
  };
}
