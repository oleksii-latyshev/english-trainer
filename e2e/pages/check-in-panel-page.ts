import { expect, type Locator, type Page } from '@playwright/test';
import type { FakeBackend } from '../fixtures/tauri';

const CAPTURE_BUFFER_MS = 400;

export class CheckInPanelPage {
  readonly phraseLabel: Locator;
  readonly footer: Locator;
  readonly smallTalk: Locator;
  readonly selfTalk: Locator;
  readonly dueToday: Locator;
  readonly focus: Locator;
  readonly sayIt: Locator;
  readonly typedAnswer: Locator;
  readonly check: Locator;
  readonly typeInstead: Locator;
  readonly sayItAgain: Locator;
  readonly done: Locator;
  readonly back: Locator;
  readonly busy: Locator;
  readonly resume: Locator;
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
    readonly page: Page,
    private readonly tauri: FakeBackend,
  ) {
    this.phraseLabel = page.getByRole('heading', { name: /^Phrase of the hour · \d\d:00$/ });
    this.footer = page.getByRole('status').filter({ hasText: /Prompts|Quiet|Focus/ });
    this.smallTalk = page.getByRole('button', { name: /Small talk/ });
    this.selfTalk = page.getByRole('button', { name: /One minute about now/ });
    this.dueToday = page.getByRole('button', { name: /Due today/ });
    this.focus = page.getByRole('button', { name: /Your focus/ });
    this.sayIt = page.getByRole('button', { name: 'Say it in English', exact: true });
    this.typedAnswer = page.getByRole('textbox', { name: 'Type your sentence' });
    this.check = page.getByRole('button', { name: 'Check', exact: true });
    this.typeInstead = page.getByRole('button', { name: 'Type instead' });
    this.sayItAgain = page.getByRole('button', { name: 'Say it again' });
    this.done = page.getByRole('button', { name: 'Done', exact: true });
    this.back = page.getByRole('button', { name: 'Back to check-ins' });
    this.busy = page.getByRole('button', { name: 'Busy 1 h' });
    this.resume = page.getByRole('button', { name: 'Resume' });
    this.openApp = page.getByRole('button', { name: 'Open app' });
    this.startSpeaking = page.getByRole('button', { name: /^(Say it|Start|Answer)$/ });
    this.stopAndSend = page.getByRole('button', { name: /^(Done|Send)$/ });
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

  text(value: string, options?: { exact?: boolean }): Locator {
    return this.page.getByText(value, options);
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
