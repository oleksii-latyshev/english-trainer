import { describe, expect, test } from 'bun:test';
import { lessonView } from '../../tests/builders';
import { cardCopy, clock, resultRows, retellHandoff, skipLabel, stepsDoneLine } from './index';

describe('lesson card', () => {
  test('invites the learner to start when there is no lesson', () => {
    expect(cardCopy(null)).toEqual({
      title: 'Lesson of the day · about 15 min',
      detail: 'Fix yesterday, talk, Debrief, Lock it in, a short retell.',
      action: 'Start lesson',
      isDone: false,
    });
  });

  test('shows the step number and the next step while in progress', () => {
    const copy = cardCopy(lessonView({ current: 'lock_in' }));
    expect(copy.title).toBe('Lesson of the day · step 4 of 6');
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
      'Skipped',
      '104 words a minute · target 120',
    ]);
  });

  test('counts the steps that were needed', () => {
    expect(stepsDoneLine(view)).toBe('3 of 4 steps today.');
  });

  test('a skipped conversation leaves nothing to debrief', () => {
    const rows = resultRows(
      lessonView({
        current: 'result',
        statuses: {
          fix_yesterday: 'done',
          talk: 'skipped',
          debrief: 'not_needed',
          lock_in: 'not_needed',
          retell: 'skipped',
        },
      }),
    );
    expect(rows.map((row) => row.note)).toEqual([
      'Done',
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
