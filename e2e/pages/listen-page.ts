import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class ListenPage {
  readonly listen: Locator;
  readonly heading: Locator;
  readonly question: Locator;
  readonly play: Locator;
  readonly showText: Locator;
  readonly hideText: Locator;
  readonly hiddenNote: Locator;
  readonly catchPhrases: Locator;
  readonly catchStage: Locator;
  readonly check: Locator;
  readonly showAnswers: Locator;
  readonly nextShadow: Locator;
  readonly shadow: Locator;
  readonly record: Locator;
  readonly stopRecording: Locator;
  readonly take: Locator;
  readonly again: Locator;
  readonly nextSentence: Locator;
  readonly finishShadowing: Locator;
  readonly notReady: Locator;
  readonly nextTalk: Locator;

  constructor(readonly page: Page) {
    this.listen = page.getByRole('region', { name: 'Listen to Eva' });
    this.heading = this.listen.getByRole('heading', { name: 'How Eva would answer' });
    this.question = this.listen.getByText('Today’s question');
    this.play = this.listen.getByRole('button', { name: 'Play' });
    this.showText = this.listen.getByRole('button', { name: 'Show the text' });
    this.hideText = this.listen.getByRole('button', { name: 'Hide the text' });
    this.hiddenNote = this.listen.getByText('The text is hidden while you listen.');
    this.catchPhrases = this.listen.getByRole('button', { name: 'Catch the phrases' });
    this.catchStage = page.getByRole('region', { name: 'Catch the phrases' });
    this.check = this.catchStage.getByRole('button', { name: 'Check', exact: true });
    this.showAnswers = this.catchStage.getByRole('button', { name: 'Show the answers' });
    this.nextShadow = this.catchStage.getByRole('button', { name: 'Next: Shadow it' });
    this.shadow = page.getByRole('region', { name: 'Shadow Eva' });
    this.record = this.shadow.getByRole('button', { name: 'Say it', exact: true });
    this.stopRecording = this.shadow.getByRole('button', { name: 'Stop recording' });
    this.take = this.shadow.getByRole('region', { name: 'Your take' });
    this.again = this.shadow.getByRole('button', { name: 'Again' });
    this.nextSentence = this.shadow.getByRole('button', { name: 'Next sentence' });
    this.finishShadowing = this.shadow.getByRole('button', { name: 'Finish' });
    this.notReady = page.getByRole('region', { name: 'Eva’s example is not ready' });
    this.nextTalk = this.notReady.getByRole('button', { name: 'Next: Talk' });
  }

  gap(position: number): Locator {
    return this.catchStage.getByRole('textbox', { name: `Gap ${position}` });
  }

  caught(answer: string): Locator {
    return this.catchStage.locator('[data-gap-state="correct"]').filter({ hasText: answer });
  }

  async say(): Promise<void> {
    await this.record.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }
}
