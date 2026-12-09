import { describe, expect, it } from 'bun:test';
import type { ConnectorProgress } from '../../types';
import { connectorStatus, connectorStreakLine } from '.';

const active: ConnectorProgress = {
  word: 'however',
  per_100_words: [0, 0.8],
  is_done: false,
  done_on: null,
  streak: 1,
  needed: 3,
};

describe('connectorStatus', () => {
  it('marks the active word as this week', () => {
    expect(connectorStatus(active)).toBe('This week');
  });

  it('names the day a word was adopted', () => {
    expect(connectorStatus({ ...active, is_done: true, done_on: '2026-12-03' })).toBe('Done 3 Dec');
  });
});

describe('connectorStreakLine', () => {
  it('counts the conversations with the active word', () => {
    expect(connectorStreakLine(active)).toBe('1 of 3 conversations with it at least twice so far.');
  });

  it('has no line once the word is done', () => {
    expect(connectorStreakLine({ ...active, is_done: true, done_on: '2026-12-03' })).toBeNull();
  });
});
