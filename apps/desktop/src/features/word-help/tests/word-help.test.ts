import { describe, expect, it } from 'bun:test';
import { AtomRegistry } from 'effect/reactivity';
import { type PracticeState, practiceStateAtom } from '@/core/practice-session';
import {
  isAskingWordAtom,
  wordAnswerAtom,
  wordAnswerEntryAtom,
  wordHelpEntryAtom,
} from '../model/atoms';
import type { WordTarget } from '../types';

const TARGET: WordTarget = { sessionId: 7, sequence: 3, question: 'How was your weekend?' };

function sessionAt(turnCount: number): PracticeState {
  return {
    tag: 'active',
    sessionId: TARGET.sessionId,
    turnCount,
    question: TARGET.question,
  } as PracticeState;
}

function registryWithAnswer() {
  const registry = AtomRegistry.make();
  registry.set(practiceStateAtom, sessionAt(2));
  registry.set(wordHelpEntryAtom, { tag: 'open', target: TARGET });
  registry.set(wordAnswerEntryAtom, { target: TARGET, word: 'мне тоже', english: 'likewise' });
  return registry;
}

describe('word help', () => {
  it('keeps the field and the answer with the question they were asked on', () => {
    const registry = registryWithAnswer();

    expect(registry.get(isAskingWordAtom)).toBe(true);
    expect(registry.get(wordAnswerAtom)?.english).toBe('likewise');
  });

  it('drops both once the talk moves to the next turn', () => {
    const registry = registryWithAnswer();

    registry.set(practiceStateAtom, sessionAt(3));

    expect(registry.get(isAskingWordAtom)).toBe(false);
    expect(registry.get(wordAnswerAtom)).toBeNull();
  });
});
