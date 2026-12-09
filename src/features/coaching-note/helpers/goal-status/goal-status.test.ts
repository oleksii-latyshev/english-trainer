import { describe, expect, it } from 'bun:test';
import { goalStatusView, offersPhrases } from '.';

describe('goal status', () => {
  it('names each status and gives it a tone', () => {
    expect(goalStatusView('reached')).toEqual({ label: 'Goal reached', tone: 'success' });
    expect(goalStatusView('not_reached')).toEqual({ label: 'Not reached yet', tone: 'warning' });
    expect(goalStatusView('checking')).toEqual({ label: 'Checking the goal…', tone: 'neutral' });
  });

  it('offers phrases only for a missed goal that has some', () => {
    expect(offersPhrases('not_reached', ['I can commit to Friday'])).toBe(true);
    expect(offersPhrases('not_reached', [])).toBe(false);
    expect(offersPhrases('reached', ['x'])).toBe(false);
    expect(offersPhrases('checking', ['x'])).toBe(false);
  });
});
