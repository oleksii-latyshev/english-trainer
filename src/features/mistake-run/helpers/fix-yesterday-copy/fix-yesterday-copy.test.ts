import { expect, it } from 'bun:test';
import type { FixYesterdayCard, FixYesterdayView, SelfFixResult } from '@/core/mistakes';
import { currentCard, phaseOf, progressLine, saidLine } from './index';

const RESULT: SelfFixResult = {
  passed: true,
  shown: false,
  note: 'You fixed it yourself.',
  keep: 'I went home.',
  typed: null,
  explanation: 'A finished time takes the past simple.',
  contrast: [],
  new_step: 2,
};

function card(position: number, overrides: Partial<FixYesterdayCard> = {}): FixYesterdayCard {
  return {
    position,
    prompt: {
      mistake_id: position + 10,
      question: 'Where were you?',
      context: null,
      said_words: [{ text: 'I', flagged: false }],
      hint_kind: 'tense',
      hint_label: 'Tense',
      hint_line: 'Which time does this talk about?',
      prefill: 'I have went home.',
    },
    result: null,
    said: null,
    ...overrides,
  };
}

const DONE = card(0, { result: RESULT, said: { heard: 'I went home', passed: true } });

it('opens the first card that is not fixed and said', () => {
  const view: FixYesterdayView = { cards: [DONE, card(1, { result: RESULT }), card(2)] };
  expect(currentCard(view, null)?.position).toBe(1);
  expect(progressLine(view, view.cards[1])).toBe('Fix yesterday · 2 of 3');
});

it('keeps a pinned card on screen until Next and ends when all are done', () => {
  const view: FixYesterdayView = { cards: [DONE] };
  expect(currentCard(view, 0)?.position).toBe(0);
  expect(currentCard(view, null)).toBeNull();
});

it('moves from fixing to saying it aloud to said', () => {
  expect(phaseOf(card(0))).toBe('fix');
  expect(phaseOf(card(0, { result: RESULT }))).toBe('say');
  expect(phaseOf(DONE)).toBe('said');
});

it('reports what was heard, and nothing when the learner moved on', () => {
  expect(saidLine(DONE)).toBe('You said it: “I went home”');
  expect(saidLine(card(0, { result: RESULT, said: { heard: 'I go', passed: false } }))).toBe(
    'You said: “I go”',
  );
  expect(saidLine(card(0, { result: RESULT, said: { heard: null, passed: false } }))).toBeNull();
});
