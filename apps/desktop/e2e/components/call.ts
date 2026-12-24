import type { Locator, Page } from '@playwright/test';

export class Call {
  readonly screen: Locator;
  readonly controls: Locator;
  readonly captions: Locator;
  readonly muteButton: Locator;
  readonly unmuteButton: Locator;
  readonly captionsButton: Locator;
  readonly typeWordButton: Locator;
  readonly endButton: Locator;
  readonly mutedStatus: Locator;
  readonly waitingStatus: Locator;
  readonly wordField: Locator;
  readonly askButton: Locator;
  readonly retryButton: Locator;

  constructor(page: Page) {
    this.screen = page.getByRole('region', { name: 'Call with Eva' });
    this.controls = page.getByRole('group', { name: 'Call controls' });
    this.captions = page.getByRole('log', { name: 'Captions' });
    this.muteButton = this.controls.getByRole('button', { name: 'Mute', exact: true });
    this.unmuteButton = this.controls.getByRole('button', { name: 'Unmute', exact: true });
    this.captionsButton = this.controls.getByRole('button', { name: 'Captions', exact: true });
    this.typeWordButton = this.controls.getByRole('button', { name: 'Type a word', exact: true });
    this.endButton = this.controls.getByRole('button', { name: 'End call', exact: true });
    this.mutedStatus = page.getByRole('heading', { name: 'You are muted', exact: true });
    this.waitingStatus = page.getByRole('heading', {
      name: 'Eva waits while you type',
      exact: true,
    });
    this.wordField = page.getByRole('textbox', {
      name: 'Forgot a word? Type it in your own language.',
    });
    this.askButton = page.getByRole('button', { name: 'Ask Eva', exact: true });
    this.retryButton = page.getByRole('button', { name: 'Retry', exact: true });
  }

  async mute(): Promise<void> {
    await this.muteButton.click();
  }

  async unmute(): Promise<void> {
    await this.unmuteButton.click();
  }

  async toggleCaptions(): Promise<void> {
    await this.captionsButton.click();
  }

  async openWordField(): Promise<void> {
    await this.typeWordButton.click();
  }

  async askForWord(word: string): Promise<void> {
    await this.wordField.fill(word);
    await this.askButton.click();
  }

  async retry(): Promise<void> {
    await this.retryButton.click();
  }

  async end(): Promise<void> {
    await this.endButton.click();
  }
}
