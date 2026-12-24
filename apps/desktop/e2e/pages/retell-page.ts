import type { Locator, Page } from '@playwright/test';

export class RetellPage {
  readonly openFromStart: Locator;
  readonly heading: Locator;
  readonly beginRound: Locator;
  readonly anotherPrompt: Locator;
  readonly timer: Locator;
  readonly roundHeading: (round: number) => Locator;
  readonly result: Locator;
  readonly reviewRound: Locator;

  constructor(readonly page: Page) {
    this.openFromStart = page
      .getByRole('region', { name: 'Retell 4/3/2' })
      .getByRole('button', { name: 'Open Retell 4/3/2' });
    this.heading = page.getByRole('heading', { name: 'Retell 4/3/2', level: 1 });
    this.beginRound = page.getByRole('button', { name: 'Begin round 1' });
    this.anotherPrompt = page.getByRole('button', { name: 'Another prompt' });
    this.timer = page.getByRole('timer');
    this.roundHeading = (round) => page.getByRole('heading', { name: `Round ${round} of 3` });
    this.result = page.getByRole('region', { name: 'Retelling result' });
    this.reviewRound = page.getByRole('button', { name: 'Review round 3' });
  }
}
