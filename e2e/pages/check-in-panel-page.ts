import { expect, type Locator, type Page } from '@playwright/test';
import type { FakeBackend } from '../fixtures/tauri';

const CAPTURE_BUFFER_MS = 400;

export class CheckInPanelPage {
  readonly heading: Locator;
  readonly smallTalk: Locator;
  readonly construction: Locator;
  readonly selfTalk: Locator;
  readonly dueToday: Locator;
  readonly focus: Locator;
  readonly sayIt: Locator;
  readonly typedAnswer: Locator;
  readonly check: Locator;
  readonly anotherOne: Locator;
  readonly notNow: Locator;
  readonly snooze: Locator;
  readonly openApp: Locator;
  readonly startSpeaking: Locator;
  readonly stopAndSend: Locator;
  readonly conversation: Locator;
  readonly finish: Locator;
  readonly debrief: Locator;
  readonly talkForTwoMinutes: Locator;
  readonly countdown: Locator;
  readonly openMistakes: Locator;
  readonly tryAgain: Locator;

  constructor(
    private readonly page: Page,
    private readonly tauri: FakeBackend,
  ) {
    this.heading = page.getByRole('heading', { name: 'Got a minute?' });
    this.smallTalk = page.getByRole('button', { name: /Small talk/ });
    this.construction = page.getByRole('button', { name: /A construction/ });
    this.selfTalk = page.getByRole('button', { name: /Self-talk/ });
    this.dueToday = page.getByRole('button', { name: /Due today/ });
    this.focus = page.getByRole('button', { name: /Your focus/ });
    this.sayIt = page.getByRole('button', { name: /Say it in English/ });
    this.typedAnswer = page.getByRole('textbox', { name: 'Type your sentence' });
    this.check = page.getByRole('button', { name: 'Check', exact: true });
    this.anotherOne = page.getByRole('button', { name: 'Another one' });
    this.notNow = page.getByRole('button', { name: 'Not now' });
    this.snooze = page.getByRole('button', { name: 'Snooze 1 h' });
    this.openApp = page.getByRole('button', { name: 'Open app' });
    this.startSpeaking = page.getByRole('button', { name: 'Start speaking' });
    this.stopAndSend = page.getByRole('button', { name: 'Stop and send' });
    this.conversation = page.getByRole('log', { name: 'Conversation' });
    this.finish = page.getByRole('button', { name: 'Finish' });
    this.talkForTwoMinutes = page.getByRole('button', { name: 'Talk for 2 minutes' });
    this.debrief = page.getByRole('button', { name: 'See the Debrief' });
    this.countdown = page.getByText(/^\d:\d\d left$/);
    this.openMistakes = page.getByRole('button', { name: 'Open Mistakes' });
    this.tryAgain = page.getByRole('button', { name: 'Try again' });
  }

  async open(): Promise<void> {
    await this.tauri.install();
    await this.page.goto('/?window=check-in');
  }

  text(value: string): Locator {
    return this.page.getByText(value);
  }

  card(name: string): Locator {
    return this.page.getByRole('region', { name, exact: true });
  }

  async answerAloud(): Promise<void> {
    await this.startSpeaking.click();
    await this.sendAnswer();
  }

  async sendAnswer(): Promise<void> {
    await expect(this.stopAndSend).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopAndSend.click();
  }
}
