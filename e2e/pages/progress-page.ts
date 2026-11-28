import type { Locator, Page } from '@playwright/test';

export class ProgressPage {
  readonly heading: Locator;
  readonly mistakes: Locator;
  readonly ownSpeech: Locator;
  readonly speaking: Locator;
  readonly everydayWords: Locator;

  constructor(page: Page) {
    this.heading = page.getByRole('heading', { name: 'Your progress' });
    this.mistakes = page.getByRole('region', { name: 'Mistakes', exact: true });
    this.ownSpeech = page.getByRole('region', { name: 'Words in your own speech' });
    this.speaking = page.getByRole('region', { name: 'Speaking', exact: true });
    this.everydayWords = page.getByRole('region', { name: 'Everyday words' });
  }

  sparkline(card: Locator, name: string): Locator {
    return card.getByRole('img', { name });
  }
}
