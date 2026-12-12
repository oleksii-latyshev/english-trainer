import { describe, expect, test } from 'bun:test';
import { lessonView } from '../../tests/builders';
import {
  cardCopy,
  clock,
  heardNote,
  paceComparison,
  phraseAgainNote,
  phrasesUsedLine,
  resultRows,
  retellHandoff,
  skipLabel,
  stepsDoneLine,
  tomorrowLines,
} from './index';

describe('lesson card', () => {
  test('invites the learner to start when there is no lesson', () => {
    expect(cardCopy(null)).toEqual({
      title: 'Lesson of the day · 30–45 min',
      detail: 'Fix yesterday, phrases, talk, Debrief, Lock it in, say it again.',
      action: 'Start lesson',
      isDone: false,
    });
  });

  test('follows the chosen length before the lesson starts', () => {
    expect(cardCopy(null, 'long')).toEqual({
      title: 'Lesson of the day · about an hour',
      detail:
        'Fix yesterday, phrases, Eva’s example to shadow, talk, Debrief, Lock it in, say it again, write it.',
      action: 'Start lesson',
      isDone: false,
    });
  });

  test('a started long lesson counts its own steps and says it is long', () => {
    const copy = cardCopy(lessonView({ length: 'long', current: 'listen' }), 'standard');
    expect(copy.title).toBe('Lesson of the day · step 3 of 9');
    expect(copy.detail).toBe('Long · Next: Listen');
  });

  test('shows the step number and the next step while in progress', () => {
    const copy = cardCopy(lessonView({ current: 'lock_in' }));
    expect(copy.title).toBe('Lesson of the day · step 5 of 7');
    expect(copy.detail).toBe('Next: Lock it in');
    expect(copy.action).toBe('Continue lesson');
  });

  test('offers the result once the lesson is done', () => {
    const copy = cardCopy(lessonView({ current: 'result' }));
    expect(copy.title).toBe('Today’s lesson is done');
    expect(copy.action).toBe('See result');
    expect(copy.isDone).toBe(true);
  });
});

describe('frame action', () => {
  test('the Debrief step reads Next step because reading it is doing it', () => {
    expect(skipLabel('debrief')).toBe('Next step');
    expect(skipLabel('talk')).toBe('Skip this step');
  });
});

describe('retell handoff', () => {
  test('lists the rounds and the pace against the target', () => {
    const handoff = retellHandoff(lessonView());
    expect(handoff.paceLine).toBe(
      '2:00, then 1:30, then 1:00. Your pace is 87 words a minute, target 120.',
    );
    expect(handoff.sourceLine).toBe('From today’s conversation');
    expect(handoff.goalLine).toBe(
      'Answer the opening question again. Use the fixes from Lock it in.',
    );
    expect(handoff.roundSeconds).toEqual([120, 90, 60]);
  });

  test('says one round when the pace is on target', () => {
    const handoff = retellHandoff(
      lessonView({
        retell: {
          round_seconds: [120],
          pace: { recent: 130, target: 120 },
          is_below_target: false,
        },
      }),
    );
    expect(handoff.paceLine).toBe(
      'One round of 2:00. Your pace is 130 words a minute, target 120.',
    );
  });

  test('leaves the pace out when there is none yet', () => {
    const handoff = retellHandoff(
      lessonView({ retell: { round_seconds: [120], pace: null, from_conversation: false } }),
    );
    expect(handoff.paceLine).toBe('One round of 2:00.');
    expect(handoff.sourceLine).toBe('A fresh prompt');
    expect(handoff.goalLine).toBe('Same topic, new telling. The words are already there.');
  });

  test('formats seconds as a clock', () => {
    expect([clock(120), clock(90), clock(60)]).toEqual(['2:00', '1:30', '1:00']);
  });
});

describe('result rows', () => {
  const view = lessonView({
    current: 'result',
    sessionId: 4,
    retellWordsPerMinute: 104,
    statuses: {
      fix_yesterday: 'not_needed',
      phrases: 'done',
      talk: 'done',
      debrief: 'done',
      lock_in: 'skipped',
      retell: 'done',
    },
  });

  test('says Done, Skipped and Nothing due per step', () => {
    expect(resultRows(view).map((row) => row.note)).toEqual([
      'Nothing due',
      'Done',
      'Done',
      'Done',
      'Skipped',
      '104 words a minute · target 120',
    ]);
  });

  test('describes the long steps in the result', () => {
    const long = lessonView({
      length: 'long',
      current: 'result',
      statuses: { listen: 'done', write: 'skipped' },
    });
    const rows = resultRows(long, '3 of 4 phrases caught · 6 sentences shadowed');
    expect(rows.find((row) => row.step === 'listen')?.note).toBe(
      '3 of 4 phrases caught · 6 sentences shadowed',
    );
    expect(rows.find((row) => row.step === 'write')?.note).toBe('Skipped');
  });

  test('counts the steps that were needed', () => {
    expect(stepsDoneLine(view)).toBe('4 of 5 steps today.');
  });

  test('a skipped conversation leaves nothing to debrief', () => {
    const rows = resultRows(
      lessonView({
        current: 'result',
        statuses: {
          fix_yesterday: 'done',
          phrases: 'not_needed',
          talk: 'skipped',
          debrief: 'not_needed',
          lock_in: 'not_needed',
          retell: 'skipped',
        },
      }),
    );
    expect(rows.map((row) => row.note)).toEqual([
      'Done',
      'No phrases today',
      'Skipped',
      'No conversation today',
      'No conversation today',
      'Skipped',
    ]);
  });

  test('shows only the pace when no target is known', () => {
    const rows = resultRows(
      lessonView({
        current: 'result',
        retellWordsPerMinute: 98,
        retell: { pace: null },
        statuses: { retell: 'done' },
      }),
    );
    expect(rows[rows.length - 1]?.note).toBe('98 words a minute');
  });
});

describe('say it again', () => {
  const fix = { mistake_id: 1, said: 'I have went.', corrected: 'I went.' };

  test('compares the pace before and after against the target', () => {
    const view = lessonView({ sayAgain: { pace_before: 87, pace_after: 104, fixes: [] } });
    expect(paceComparison(view)).toBe('87 → 104 words a minute · target 120');
  });

  test('shows only the new pace when the conversation had none', () => {
    const view = lessonView({
      retell: { pace: null },
      sayAgain: { pace_before: null, pace_after: 104, fixes: [] },
    });
    expect(paceComparison(view)).toBe('104 words a minute');
  });

  test('has no comparison before the retell is done', () => {
    expect(paceComparison(lessonView())).toBeNull();
  });

  test('names what was heard of each fix', () => {
    expect(heardNote('kept')).toBe('Kept the fix');
    expect(heardNote('came_back')).toBe('Came back');
    expect(heardNote('not_said')).toBe('Not said this time');
  });

  test('lists tomorrow with the fixes that came back today', () => {
    const view = lessonView({
      tomorrow: [
        { ...fix, came_back: true },
        { ...fix, mistake_id: 2, came_back: false },
      ],
    });
    expect(tomorrowLines(view)).toEqual([
      { mistakeId: 1, text: 'I went.', note: 'Came back today' },
      { mistakeId: 2, text: 'I went.', note: null },
    ]);
  });
});

describe('phrases of the day', () => {
  const phrase = {
    phrase: 'sort out',
    meaning: 'To fix a problem.',
    in_conversation: null,
    in_say_again: null,
  };

  test('counts the phrases used in the conversation', () => {
    expect(
      phrasesUsedLine([
        { ...phrase, in_conversation: 'We sort out bugs.' },
        phrase,
        { ...phrase, in_conversation: 'I sorted out the list.' },
      ]),
    ).toBe('Phrases of the day · 2 of 3 used');
  });

  test('compares the conversation with Say it again', () => {
    expect(phraseAgainNote({ ...phrase, in_conversation: 'A.', in_say_again: 'B.' })).toBe(
      'Used both times',
    );
    expect(phraseAgainNote({ ...phrase, in_say_again: 'B.' })).toBe('New in Say it again');
    expect(phraseAgainNote({ ...phrase, in_conversation: 'A.' })).toBe('Only in the conversation');
    expect(phraseAgainNote(phrase)).toBe('Not used yet');
  });

  test('asks Say it again to use the phrases of the day', () => {
    const view = lessonView({
      phrases: [phrase, { ...phrase, phrase: 'keep track of' }],
    });
    expect(retellHandoff(view).goalLine).toBe(
      'Answer the opening question again. Use the fixes from Lock it in and today’s phrases: sort out, keep track of.',
    );
  });
});
