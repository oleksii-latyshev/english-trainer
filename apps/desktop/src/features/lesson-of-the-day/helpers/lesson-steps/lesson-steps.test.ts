import { describe, expect, test } from 'bun:test';
import { lessonView } from '../../tests/builders';
import { stepNumber, stripItems } from './index';

describe('step strip', () => {
  test('shows seven steps in order with their numbers', () => {
    const items = stripItems(lessonView());
    expect(items.map((item) => item.label)).toEqual([
      'Fix yesterday',
      'Phrases',
      'Talk',
      'Debrief',
      'Lock it in',
      'Say it again',
      'Result',
    ]);
    expect(items.map((item) => item.number)).toEqual([1, 2, 3, 4, 5, 6, 7]);
  });

  test('marks done, skipped and not needed steps and the current one', () => {
    const items = stripItems(
      lessonView({
        current: 'retell',
        statuses: {
          fix_yesterday: 'not_needed',
          phrases: 'done',
          talk: 'done',
          debrief: 'done',
          lock_in: 'skipped',
          retell: 'pending',
        },
      }),
    );
    expect(items.map((item) => item.state)).toEqual([
      'skipped',
      'done',
      'done',
      'done',
      'skipped',
      'current',
      'pending',
    ]);
  });

  test('the result is the current step once every real step is settled', () => {
    const items = stripItems(
      lessonView({
        current: 'result',
        statuses: {
          fix_yesterday: 'done',
          phrases: 'done',
          talk: 'done',
          debrief: 'done',
          lock_in: 'done',
          retell: 'done',
        },
      }),
    );
    expect(items[items.length - 1]?.state).toBe('current');
  });

  test('numbers a step by its place', () => {
    expect(stepNumber(lessonView(), 'lock_in')).toBe(5);
  });

  test('a standard lesson leaves out Listen and Write', () => {
    const steps = stripItems(lessonView()).map((item) => item.step);
    expect(steps).not.toContain('listen');
    expect(steps).not.toContain('write');
  });

  test('a long lesson listens before Talk and writes after Say it again', () => {
    const items = stripItems(lessonView({ length: 'long' }));
    expect(items.map((item) => item.label)).toEqual([
      'Fix yesterday',
      'Phrases',
      'Listen',
      'Talk',
      'Debrief',
      'Lock it in',
      'Say it again',
      'Write',
      'Result',
    ]);
    expect(stepNumber(lessonView({ length: 'long' }), 'talk')).toBe(4);
  });
});
