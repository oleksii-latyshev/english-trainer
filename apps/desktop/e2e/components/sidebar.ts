import type { Locator, Page } from '@playwright/test';

export class Sidebar {
  readonly growthCard: Locator;
  readonly mistakesBadge: Locator;
  readonly progressBlock: Locator;
  readonly talkButton: Locator;

  constructor(private readonly page: Page) {
    this.talkButton = page.getByRole('button', { name: 'Talk', exact: true });
    this.progressBlock = page.getByRole('region', { name: 'Last 30 days' });
    this.mistakesBadge = page.getByRole('button', { name: 'Mistakes, 3 due' });
    this.growthCard = page.getByRole('button', { name: /^Eva's growth/ });
  }

  async openTalk(): Promise<void> {
    await this.talkButton.click();
  }

  async openMemory(): Promise<void> {
    await this.page.getByRole('button', { name: /^Memory/ }).click();
  }

  async openMistakes(): Promise<void> {
    await this.page.getByRole('button', { name: /^Mistakes/ }).click();
  }

  async openGrowth(): Promise<void> {
    await this.growthCard.click();
  }

  async openProgress(): Promise<void> {
    await this.page.getByRole('button', { name: 'Progress', exact: true }).click();
  }

  async openProgressFromBlock(): Promise<void> {
    await this.progressBlock.getByRole('button', { name: /^Progress/ }).click();
  }

  async openSettings(): Promise<void> {
    await this.page.getByRole('button', { name: 'Settings', exact: true }).click();
  }
}
