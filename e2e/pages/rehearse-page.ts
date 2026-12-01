import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class RehearsePage {
  readonly heading: Locator;
  readonly finishLater: Locator;
  readonly recordAnswer: Locator;
  readonly stopRecording: Locator;
  readonly again: Locator;
  readonly nextPass: Locator;
  readonly nextAnswer: Locator;
  readonly finish: Locator;
  readonly peek: Locator;
  readonly hearAgain: Locator;
  readonly done: Locator;
  readonly summary: Locator;
  readonly note: Locator;

  constructor(private readonly page: Page) {
    this.heading = page.getByRole('heading', { name: 'Rehearse', exact: true });
    this.finishLater = page.getByRole('button', { name: 'Finish later' });
    this.recordAnswer = page.getByRole('button', { name: 'Record answer' });
    this.stopRecording = page.getByRole('button', { name: 'Stop recording' });
    this.again = page.getByRole('button', { name: 'Again', exact: true });
    this.nextPass = page.getByRole('button', { name: 'Next pass', exact: true });
    this.nextAnswer = page.getByRole('button', { name: 'Next answer', exact: true });
    this.finish = page.getByRole('button', { name: 'Finish', exact: true });
    this.peek = page.getByRole('button', { name: 'Peek at first letters' });
    this.hearAgain = page.getByRole('button', { name: 'Hear the question again' });
    this.done = page.getByRole('button', { name: 'Done', exact: true });
    this.summary = page.getByRole('region', { name: 'Rehearse summary' });
    this.note = page.getByRole('status').filter({ hasText: /marked word/ });
  }

  position(text: string): Locator {
    return this.page.getByText(text, { exact: true });
  }

  card(pass: string): Locator {
    return this.page.getByRole('region', { name: pass, exact: true });
  }

  async sayIt(): Promise<void> {
    await this.recordAnswer.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }
}
