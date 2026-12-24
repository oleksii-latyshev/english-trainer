import { describe, expect, it } from 'bun:test';
import { calmLine, sinceLine, trendLine, usesLine } from '.';

describe('usesLine', () => {
  it('counts the uses today', () => {
    expect(usesLine(6)).toBe('6 times today');
    expect(usesLine(1)).toBe('Once today');
    expect(usesLine(0)).toBe('Not once today');
  });
});

describe('trendLine', () => {
  it('lists the uses per talk, oldest first', () => {
    expect(trendLine([13, 15, 12, 7, 6])).toBe('13 → 15 → 12 → 7 → 6 in your last five talks');
  });

  it('names fewer talks', () => {
    expect(trendLine([4, 2])).toBe('4 → 2 in your last two talks');
  });

  it('says nothing for a single talk', () => {
    expect(trendLine([6])).toBeNull();
  });
});

describe('sinceLine', () => {
  it('writes the day the phrase was chosen', () => {
    expect(sinceLine('2026-12-03')).toBe('since 3 Dec');
  });
});

describe('calmLine', () => {
  const card = { in_session: 0, calm_conversations: 1, calm_needed: 3, is_done: false };

  it('counts the calm conversations still needed', () => {
    expect(calmLine(card)).toBe('Not once today — 2 more conversations like this and it is done.');
  });

  it('uses the singular for the last one', () => {
    expect(calmLine({ ...card, calm_conversations: 2 })).toBe(
      'Not once today — 1 more conversation like this and it is done.',
    );
  });

  it('counts a single use as calm too', () => {
    expect(calmLine({ ...card, in_session: 1 })).toBe(
      'Once today — 2 more conversations like this and it is done.',
    );
  });

  it('has no calm line while the phrase is used a lot', () => {
    expect(calmLine({ ...card, in_session: 6 })).toBeNull();
  });

  it('shows a calm done line', () => {
    expect(calmLine({ ...card, is_done: true, calm_conversations: 3 })).toBe(
      'Done. You dropped it.',
    );
  });
});
