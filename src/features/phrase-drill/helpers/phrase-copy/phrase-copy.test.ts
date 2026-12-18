import { describe, expect, test } from 'bun:test';
import type { PhraseMaterial, PhraseStage } from '@/core/phrase-drill';
import {
  alsoAccepted,
  bubbleText,
  buildMissNote,
  buildNote,
  earlierNote,
  fillNote,
  headLine,
  highlight,
  placedAnswer,
  placedMarks,
  poolIndexes,
  sourceLabel,
  stageIndex,
  summaryTitle,
  usedNote,
} from './index';

describe('source labels', () => {
  test('names each source in the learner’s terms', () => {
    expect(sourceLabel('word_gap', null)).toBe('A word you were missing');
    expect(sourceLabel('calque', 'Word for word from «если говорить о»')).toBe(
      'Instead of a Russian pattern',
    );
    expect(sourceLabel('linking_word', null)).toBe('Linking word of the week');
    expect(sourceLabel('upgrade', null)).toBe('One step up');
    expect(sourceLabel('debrief', null)).toBe('From your Debrief');
    expect(sourceLabel('topic', null)).toBe('For today’s topic');
  });

  test('a plain word names the word it replaces', () => {
    expect(sourceLabel('plain_word', 'also')).toBe('Instead of “also”');
  });
});

describe('stage copy', () => {
  test('orders the stages Meet, Build, Fill, Use', () => {
    const stages: PhraseStage[] = ['meet', 'build', 'fill', 'use'];
    expect(stages.map(stageIndex)).toEqual([0, 1, 2, 3]);
  });

  test('Eva says the phrase question in the Use stage', () => {
    expect(bubbleText('build', 'Q?')).toBe('Now build the sentence.');
    expect(bubbleText('use', 'How does your team plan?')).toBe('How does your team plan?');
  });

  test('numbers the phrase from one', () => {
    expect(headLine({ position: 1, stage: 'build' }, 4)).toBe('Phrase 2 of 4 · Build');
  });

  test('titles the summary by count', () => {
    expect(summaryTitle(1)).toBe('1 phrase for today’s talk.');
    expect(summaryTitle(4)).toBe('4 phrases for today’s talk.');
  });
});

describe('results', () => {
  test('Build says built it, close or here is one way', () => {
    expect(buildNote(false, true)).toBe('Built it');
    expect(buildNote(false, false)).toBe('Close — here is one way to say it');
    expect(buildNote(true, false)).toBe('Here is one way to say it');
  });

  test('Fill names what was written and what fits', () => {
    expect(fillNote(false, false, 'roll', 'roll out')).toBe(
      'Not quite. You wrote “roll”; the sentence needs “roll out”.',
    );
    expect(fillNote(false, true, 'roll out', 'roll out')).toBe('Right.');
    expect(fillNote(true, false, null, 'roll out')).toBe('Here it is.');
  });

  test('Use says whether the phrase was heard', () => {
    expect(usedNote('roll out', true)).toBe('You used it.');
    expect(usedNote('roll out', false)).toBe('I did not hear “roll out”.');
  });
});

describe('build words', () => {
  const words = ['I', 'moved', 'the', 'ticket', 'the'];

  test('joins the placed words in the order they were tapped', () => {
    expect(placedAnswer(words, [0, 1, 4])).toBe('I moved the');
  });

  test('keeps duplicate words apart by position', () => {
    expect(poolIndexes(words, [2])).toEqual([0, 1, 3, 4]);
  });
});

describe('placed marks', () => {
  test('each placed word is right only in its place in an accepted version', () => {
    const words = ['out', 'We', 'rolled', 'it'];
    expect(placedMarks(words, [1, 2, 0, 3], ['We rolled out it.'])).toEqual([
      true,
      true,
      true,
      true,
    ]);
    expect(placedMarks(words, [1, 0, 2], ['We rolled out it.'])).toEqual([true, false, false]);
  });

  test('a word in the place of another accepted version is right', () => {
    const words = ['today', 'We', 'rolled', 'it', 'out'];
    const accepted = ['We rolled it out today.', 'Today we rolled it out.'];
    expect(placedMarks(words, [0, 1, 2], accepted)).toEqual([true, true, true]);
  });
});

describe('build check notes', () => {
  const material: PhraseMaterial = {
    phrase: 'sort out',
    source: 'calque',
    source_note: null,
    said: null,
    better: null,
    meaning: 'To deal with a problem until it is solved.',
    when: null,
    not_when: null,
    pattern: null,
    collocations: [],
    examples: [],
    forms: ['sort out', 'sorted out'],
    build_words: [],
    gap: { before: '', answer: 'sort out', after: '' },
    hint: 's… o…',
    question: 'What did you fix last week?',
    session_id: null,
    build_sentence: 'I need to sort out this bug before the release.',
    build_accepted: [
      'I need to sort out this bug before the release.',
      'Before the release I need to sort out this bug.',
    ],
    build_distractors: ['with', 'on'],
  };

  test('names a distractor that was left in', () => {
    expect(buildMissNote(material, 'I need to sort out with this bug before the release')).toBe(
      '“with” does not belong in this sentence.',
    );
  });

  test('says when words are missing', () => {
    expect(buildMissNote(material, 'I need to sort out this bug')).toBe(
      'Some words are still missing.',
    );
  });

  test('asks to keep the phrase in one piece', () => {
    expect(buildMissNote(material, 'I need to sort this bug out before the release')).toBe(
      'Keep “sort out” in one piece.',
    );
  });

  test('otherwise the order is different', () => {
    expect(buildMissNote(material, 'I need to sort out the bug before this release')).toBe(
      'The words are in a different order.',
    );
  });

  test('lists the other accepted orders', () => {
    expect(alsoAccepted(material)).toBe(
      'Also accepted: “Before the release I need to sort out this bug.”',
    );
    expect(alsoAccepted({ ...material, build_accepted: [] })).toBeNull();
  });
});

describe('highlight', () => {
  test('marks the phrase in any case', () => {
    expect(highlight('When it comes to testing, we do it.', ['when it comes to'])).toEqual([
      { text: 'When it comes to', isMatch: true },
      { text: ' testing, we do it.', isMatch: false },
    ]);
  });

  test('marks the longest matching form', () => {
    expect(highlight('We rolled out the fix.', ['roll out', 'rolled out'])).toEqual([
      { text: 'We ', isMatch: false },
      { text: 'rolled out', isMatch: true },
      { text: ' the fix.', isMatch: false },
    ]);
  });

  test('leaves text without a form alone', () => {
    expect(highlight('Nothing here.', ['roll out'])).toEqual([
      { text: 'Nothing here.', isMatch: false },
    ]);
  });

  test('does not read the phrase as a pattern', () => {
    expect(highlight('Use a (b) c.', ['(b)'])).toEqual([
      { text: 'Use a ', isMatch: false },
      { text: '(b)', isMatch: true },
      { text: ' c.', isMatch: false },
    ]);
  });
});

function answered(answer: string | null, used: boolean, counted: boolean) {
  return { answer, used, counted };
}

describe('earlier phrases', () => {
  test('only a spoken answer with the phrase moves it up', () => {
    expect(earlierNote('sort out', answered('I sort it out', true, true))).toEqual({
      passed: true,
      title: 'You remembered it.',
      note: 'It moves up in Memory.',
    });
    expect(earlierNote('sort out', answered('sort out', true, false)).note).toBe(
      'Typed answers keep it due. Say it aloud next time to move it up.',
    );
  });

  test('a miss names the phrase, Show me keeps it due', () => {
    expect(earlierNote('sort out', answered('fix it', false, true)).title).toBe(
      'I did not hear “sort out”.',
    );
    expect(earlierNote('sort out', answered('fix it', false, false)).title).toBe(
      'I did not see “sort out”.',
    );
    expect(earlierNote('sort out', answered(null, false, false))).toEqual({
      passed: false,
      title: 'Here it is.',
      note: 'It stays due and comes back tomorrow.',
    });
  });
});
