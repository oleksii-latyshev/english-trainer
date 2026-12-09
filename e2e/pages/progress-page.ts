import type { Locator, Page } from '@playwright/test';

export class ProgressPage {
  readonly heading: Locator;
  readonly mistakes: Locator;
  readonly ownSpeech: Locator;
  readonly speaking: Locator;
  readonly pace: Locator;
  readonly paceTarget: (wordsPerMinute: number) => Locator;
  readonly tryRetell: Locator;
  readonly everydayWords: Locator;
  readonly crutches: Locator;
  readonly connectors: Locator;
  readonly activity: Locator;
  readonly thisWeek: Locator;

  constructor(page: Page) {
    this.heading = page.getByRole('heading', { name: 'Your progress' });
    this.mistakes = page.getByRole('region', { name: 'Mistakes', exact: true });
    this.ownSpeech = page.getByRole('region', { name: 'Words in your own speech' });
    this.speaking = page.getByRole('region', { name: 'Speaking', exact: true });
    this.pace = page.getByRole('region', { name: 'Speaking pace' });
    this.paceTarget = (wordsPerMinute) =>
      this.pace
        .getByRole('group', { name: 'Pace target in words per minute' })
        .getByRole('button', { name: String(wordsPerMinute), exact: true });
    this.tryRetell = this.pace.getByRole('button', { name: 'Try Retell 4/3/2' });
    this.activity = page.getByRole('region', { name: 'Speaking activity' });
    this.thisWeek = this.activity.getByText(/This week \d of 7 days/);
    this.crutches = page.getByRole('region', { name: 'Phrases you lean on' });
    this.connectors = page.getByRole('region', { name: 'Linking words you are adding' });
    this.everydayWords = page.getByRole('region', { name: 'Everyday words' });
  }

  sparkline(card: Locator, name: string): Locator {
    return card.getByRole('img', { name });
  }
}
