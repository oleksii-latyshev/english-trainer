import { expect, type Locator, type Page } from '@playwright/test';
import type { FakeBackend } from '../fixtures/tauri';

const CAPTURE_BUFFER_MS = 400;
const OFFER_EVENT = 'check-in-card-offer';

export class CheckInCardPage {
  readonly sayIt: Locator;
  readonly talkForAMinute: Locator;
  readonly typeInstead: Locator;
  readonly typedAnswer: Locator;
  readonly sayItAgain: Locator;
  readonly done: Locator;
  readonly later: Locator;
  readonly busy: Locator;
  readonly undo: Locator;
  readonly offerLine: Locator;
  readonly card: Locator;

  constructor(
    readonly page: Page,
    private readonly tauri: FakeBackend,
  ) {
    this.sayIt = page.getByRole('button', { name: 'Say it', exact: true });
    this.talkForAMinute = page.getByRole('button', { name: 'Talk for a minute' });
    this.typeInstead = page.getByRole('button', { name: 'Type instead' });
    this.typedAnswer = page.getByRole('textbox', { name: 'Type your sentence' });
    this.sayItAgain = page.getByRole('button', { name: 'Say it again' });
    this.done = page.getByRole('button', { name: 'Done', exact: true });
    this.later = page.getByRole('button', { name: 'Later', exact: true });
    this.busy = page.getByRole('button', { name: 'Busy 1 h' });
    this.undo = page.getByRole('button', { name: 'Undo' });
    this.offerLine = page.getByTestId('offer-line');
    this.card = page.getByRole('heading', { level: 1 });
  }

  async open(options: { fakeClock?: boolean } = {}): Promise<void> {
    await this.tauri.install();
    if (options.fakeClock) await this.page.clock.install();
    await this.page.goto('/?window=check-in-card');
  }

  async offer(kind: 'construction' | 'self_talk'): Promise<void> {
    await this.page.waitForFunction(
      (event) => window.__ET_CHECK_IN__?.isListening(event) === true,
      OFFER_EVENT,
    );
    await this.page.evaluate((payload) => window.__ET_CHECK_IN__.offer(payload), kind);
  }

  text(value: string | RegExp): Locator {
    return this.page.getByText(value);
  }

  region(name: string): Locator {
    return this.page.getByRole('region', { name, exact: true });
  }

  async passTime(ms: number): Promise<void> {
    await this.page.clock.runFor(ms);
  }

  async answerAloud(start: Locator): Promise<void> {
    await start.click();
    const send = this.page.getByRole('button', { name: 'Done', exact: true });
    await expect(send).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await send.click();
  }
}
