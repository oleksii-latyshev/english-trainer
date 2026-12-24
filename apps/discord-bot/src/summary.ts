import type { Line, Note } from './talk.ts';

const MAX_NOTES = 3;

export function summary(talk: {
  minutes: number;
  spokenMinutes: number;
  lines: Line[];
  notes: Note[];
  liveProblem?: string;
}) {
  const words = talk.lines
    .filter((line) => line.who === 'learner')
    .flatMap((line) => line.text.trim().split(/\s+/)).length;
  const unique = [...new Map(talk.notes.map((note) => [note.better.toLowerCase(), note])).values()];
  const head = `We talked for ${talk.minutes} min. You spoke for about ${talk.spokenMinutes} min, ${words} words.`;
  const fixed = unique.filter((note) => note.outcome === 'self_fixed').length;
  const extra = [
    fixed > 0 ? `You fixed ${fixed} yourself.` : '',
    talk.liveProblem ? `Without Gemini Live: ${talk.liveProblem}` : '',
  ].filter(Boolean);
  if (unique.length === 0) return [head, ...extra].join('\n');
  const kept = unique
    .slice(0, MAX_NOTES)
    .map(({ said, better, why }) => `- ~~${said}~~ → **${better}**\n  ${why}`);
  return `${[head, ...extra].join('\n')}\n\nWorth keeping:\n${kept.join('\n')}`.slice(0, 1900);
}
