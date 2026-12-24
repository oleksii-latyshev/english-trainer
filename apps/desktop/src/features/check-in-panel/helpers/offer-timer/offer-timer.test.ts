import { expect, it } from 'bun:test';
import { OFFER_MS, OFFER_TICK_MS, offerShare, offerStep } from './index';

it('drains by one tick and stops at zero', () => {
  expect(offerStep(OFFER_MS)).toBe(OFFER_MS - OFFER_TICK_MS);
  expect(offerStep(40)).toBe(0);
  expect(offerStep(0)).toBe(0);
});

it('shows the share of the minute that is left', () => {
  expect(offerShare(OFFER_MS)).toBe(100);
  expect(offerShare(OFFER_MS / 2)).toBe(50);
  expect(offerShare(0)).toBe(0);
});
