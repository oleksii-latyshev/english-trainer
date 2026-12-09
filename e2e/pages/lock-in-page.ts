import { expect, type Locator, type Page } from '@playwright/test';

import { lockInGapWords, lockInItems } from '../data/lock-in';

const CAPTURE_BUFFER_MS = 350;

export class LockInPage {
  readonly heading: Locator;
  readonly finishLater: Locator;
  readonly gapField: Locator;
  readonly writeField: Locator;
  readonly submit: Locator;
  readonly next: Locator;
  readonly hearIt: Locator;
  readonly done: Locator;
  readonly rehearseAnswers: Locator;
  readonly summary: Locator;
  readonly right: Locator;
  readonly notQuite: Locator;
  readonly comesBack: Locator;
  readonly onceMore: Locator;
  readonly recordAnswer: Locator;
  readonly stopRecording: Locator;
  readonly blank: Locator;
  readonly check: Locator;
  readonly showMe: Locator;
  readonly sayFixButton: Locator;
  readonly fixed: Locator;
  readonly shownNote: Locator;

  constructor(private readonly page: Page) {
    this.heading = page.getByRole('heading', { name: 'Lock it in', exact: true });
    this.finishLater = page.getByRole('button', { name: 'Finish later' });
    this.gapField = page.getByRole('textbox', { name: 'Missing words' });
    this.writeField = page.getByRole('textbox', { name: 'Your corrected sentence' });
    this.submit = page.getByRole('button', { name: 'Submit' });
    this.next = page.getByRole('button', { name: 'Next', exact: true });
    this.hearIt = page.getByRole('button', { name: 'Hear it' });
    this.done = page.getByRole('button', { name: 'Done', exact: true });
    this.rehearseAnswers = page.getByRole('button', { name: 'Rehearse phrases' });
    this.summary = page.getByRole('region', { name: 'Lock it in summary' });
    this.right = page.getByText('Right.', { exact: true });
    this.notQuite = page.getByText('Not quite — here is the version to keep.');
    this.comesBack = page.getByText('This one comes back once more at the end of the round.');
    this.onceMore = page.getByText('Once more. Practice only, it does not change your schedule.');
    this.recordAnswer = page.getByRole('button', { name: 'Record answer' });
    this.stopRecording = page.getByRole('button', { name: 'Stop recording' });
    this.blank = page.getByRole('img', { name: 'blank' });
    this.check = page.getByRole('button', { name: 'Check', exact: true });
    this.showMe = page.getByRole('button', { name: 'Show me', exact: true });
    this.sayFixButton = page.getByRole('button', { name: 'Say it', exact: true });
    this.fixed = page.getByText('You fixed it yourself.', { exact: true });
    this.shownNote = page.getByText('Here is the version to keep.', { exact: true });
  }

  position(text: string): Locator {
    return this.page.getByText(text, { exact: true });
  }

  card(round: string): Locator {
    return this.page.getByRole('region', { name: round, exact: true });
  }

  option(text: string): Locator {
    return this.page.getByRole('button', { name: text, exact: true });
  }

  async choose(text: string): Promise<void> {
    await this.option(text).click();
  }

  async fillGap(words: string): Promise<void> {
    await this.gapField.fill(words);
    await this.submit.click();
  }

  async write(sentence: string): Promise<void> {
    await this.writeField.fill(sentence);
    await this.submit.click();
  }

  async fix(sentence: string): Promise<void> {
    await this.writeField.fill(sentence);
    await this.check.click();
  }

  async sayFix(): Promise<void> {
    await this.sayFixButton.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }

  async skipFix(): Promise<void> {
    await this.showMe.click();
    await this.next.click();
  }

  async sayIt(): Promise<void> {
    await this.recordAnswer.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }

  async playRound(round: number): Promise<void> {
    for (const item of lockInItems) {
      if (round === 1) await this.choose(item.corrected);
      if (round === 2) await this.fillGap(lockInGapWords[item.mistake_id]);
      if (round === 3) await this.write(item.corrected);
      if (round === 4) await this.sayIt();
      await expect(this.right).toBeVisible();
      await this.next.click();
    }
  }
}
