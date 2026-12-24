import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class SayBetterPage {
  readonly action: Locator;
  readonly recordAnswer: Locator;
  readonly stopRecording: Locator;
  readonly next: Locator;
  readonly finish: Locator;
  readonly skip: Locator;
  readonly backToMistakes: Locator;
  readonly versionToKeep: Locator;
  readonly summary: Locator;

  constructor(private readonly page: Page) {
    this.action = page.getByRole('button', { name: /^Say it better/ });
    this.recordAnswer = page.getByRole('button', { name: 'Record answer' });
    this.stopRecording = page.getByRole('button', { name: 'Stop recording' });
    this.next = page.getByRole('button', { name: 'Next →' });
    this.finish = page.getByRole('button', { name: 'Finish' });
    this.skip = page.getByRole('button', { name: 'Skip' });
    this.backToMistakes = page.getByRole('button', { name: 'Back to Mistakes' });
    this.versionToKeep = page.getByText('Here is the version to keep');
    this.summary = page.getByRole('region', { name: 'Review summary' });
  }

  progress(position: number, total: number): Locator {
    return this.page.getByRole('img', { name: `Answer ${position} of ${total}` });
  }

  async answerAloud(): Promise<void> {
    await this.recordAnswer.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }
}
