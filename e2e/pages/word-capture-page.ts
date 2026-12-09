import type { Locator, Page } from '@playwright/test';
import type { FakeBackend } from '../fixtures/tauri';

export class WordCapturePage {
  readonly save: Locator;
  readonly close: Locator;
  readonly openMemory: Locator;
  readonly allowAccess: Locator;
  readonly wordField: Locator;

  constructor(
    private readonly page: Page,
    private readonly tauri: FakeBackend,
  ) {
    this.save = page.getByRole('button', { name: 'Save', exact: true });
    this.close = page.getByRole('button', { name: 'Close', exact: true }).last();
    this.openMemory = page.getByRole('button', { name: 'Open Memory' });
    this.allowAccess = page.getByRole('button', { name: 'Allow access' });
    this.wordField = page.getByRole('textbox', { name: 'Word or phrase' });
  }

  async open(): Promise<void> {
    await this.tauri.install();
    await this.page.goto('/?window=word-capture');
  }

  heading(name: string): Locator {
    return this.page.getByRole('heading', { name });
  }

  text(value: string | RegExp): Locator {
    return this.page.getByText(value);
  }

  async lookUp(word: string): Promise<void> {
    await this.wordField.fill(word);
    await this.wordField.press('Enter');
  }

  async pressEscape(): Promise<void> {
    await this.wordField.press('Escape');
  }
}
