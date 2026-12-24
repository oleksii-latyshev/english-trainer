import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class RehearsePage {
  readonly heading: Locator;
  readonly finishLater: Locator;
  readonly gotIt: Locator;
  readonly missingWords: Locator;
  readonly check: Locator;
  readonly recordAnswer: Locator;
  readonly stopRecording: Locator;
  readonly hearQuestionAgain: Locator;
  readonly next: Locator;
  readonly finish: Locator;
  readonly tryAgain: Locator;
  readonly done: Locator;
  readonly summary: Locator;
  readonly result: Locator;
  readonly eva: Locator;

  constructor(private readonly page: Page) {
    this.heading = page.getByRole('heading', { name: 'Rehearse', exact: true });
    this.finishLater = page.getByRole('button', { name: 'Finish later', exact: true });
    this.gotIt = page.getByRole('button', { name: 'Got it', exact: true });
    this.missingWords = page.getByRole('textbox', { name: 'The missing words' });
    this.check = page.getByRole('button', { name: 'Check', exact: true });
    this.recordAnswer = page.getByRole('button', { name: 'Record answer' });
    this.stopRecording = page.getByRole('button', { name: 'Stop recording' });
    this.hearQuestionAgain = page.getByRole('button', { name: 'Hear the question again' });
    this.next = page.getByRole('button', { name: 'Next', exact: true });
    this.finish = page.getByRole('button', { name: 'Finish', exact: true });
    this.tryAgain = page.getByRole('button', { name: 'Try again' });
    this.done = page.getByRole('button', { name: 'Done', exact: true });
    this.summary = page.getByRole('region', { name: 'Rehearse summary' });
    this.result = page.getByRole('status').filter({ hasText: /Right\.|Not quite|You used it/ });
    this.eva = page.getByLabel('Eva', { exact: true });
  }

  position(text: string): Locator {
    return this.page.getByText(text, { exact: true });
  }

  step(name: string): Locator {
    return this.page.getByRole('region', { name, exact: true });
  }

  async fillIn(text: string): Promise<void> {
    await this.missingWords.fill(text);
    await this.check.click();
  }

  async sayIt(): Promise<void> {
    await this.recordAnswer.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }
}
