import { expect, it } from 'bun:test';
import { cardText, nudgeText } from '.';

it('names the request that turning nudges on leads to', () => {
  expect(nudgeText({ nudges: false, card: false })).toContain('asked to allow notifications');
  expect(nudgeText({ nudges: false, card: true })).toContain('asked to share your Focus status');
  expect(nudgeText({ nudges: false, card: true })).not.toContain('notifications');
});

it('promises a Focus request for the card only while nudges are on', () => {
  expect(cardText({ nudges: true, card: false })).toContain('Focus status');
  expect(cardText({ nudges: false, card: false })).not.toContain('Focus');
});
