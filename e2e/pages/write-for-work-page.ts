import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class WriteForWorkPage {
  readonly openFromStart: Locator;
  readonly heading: Locator;
  readonly message: Locator;
  readonly checkButton: Locator;
  readonly tryAgain: Locator;
  readonly cancelCheck: Locator;
  readonly feedback: Locator;
  readonly sayIt: Locator;
  readonly hideAndSay: Locator;
  readonly record: Locator;
  readonly stopRecording: Locator;
  readonly nextPart: Locator;
  readonly finish: Locator;
  readonly summary: Locator;
  readonly lessonHeading: Locator;
  readonly dayPhrases: Locator;
  readonly next: Locator;

  constructor(readonly page: Page) {
    this.openFromStart = page
      .getByRole('region', { name: 'Write for work' })
      .getByRole('button', { name: 'Open Write for work' });
    this.heading = page.getByRole('heading', { name: 'Write for work', level: 1 });
    this.message = page.getByRole('textbox', { name: 'Your reply in the thread' });
    this.checkButton = page.getByRole('button', { name: 'Check my message' });
    this.tryAgain = page.getByRole('button', { name: 'Try again' });
    this.cancelCheck = page.getByRole('button', { name: 'Cancel and edit' });
    this.feedback = page.getByRole('region', { name: 'Feedback on your message' });
    this.sayIt = page.getByRole('button', { name: 'Say it', exact: true });
    this.hideAndSay = page.getByRole('button', { name: 'Hide it and say it' });
    this.record = page.getByRole('button', { name: 'Record', exact: true });
    this.stopRecording = page.getByRole('button', { name: 'Stop recording' });
    this.nextPart = page.getByRole('button', { name: 'Next part' });
    this.finish = page.getByRole('button', { name: 'Finish', exact: true });
    this.summary = page.getByRole('region', { name: 'Write for work summary' });
    this.lessonHeading = page.getByRole('heading', { name: 'Write it at work', level: 1 });
    this.dayPhrases = page.getByRole('region', { name: 'Phrases of the day' });
    this.next = this.summary.getByRole('button', { name: 'Next', exact: true });
  }

  kind(name: string): Locator {
    return this.page.getByRole('button', { name });
  }

  tick(phrase: string): Locator {
    return this.dayPhrases.getByRole('listitem').filter({ hasText: phrase });
  }

  part(label: string): Locator {
    return this.page.getByRole('region', { name: label });
  }

  async speakPart(): Promise<void> {
    await this.hideAndSay.click();
    await this.record.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }
}
