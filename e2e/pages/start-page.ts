import type { Locator, Page } from '@playwright/test';

export class StartPage {
  readonly heading: Locator;
  readonly startButton: Locator;
  readonly chatButton: Locator;
  readonly tryAgainButton: Locator;
  readonly openConversation: Locator;
  readonly warmupSwitch: Locator;
  readonly skipWarmupButton: Locator;
  readonly retryFinishButton: Locator;
  readonly emptyWarmupHeading: Locator;
  readonly topicField: Locator;
  readonly summary: Locator;
  readonly changeButton: Locator;
  readonly changePanel: Locator;
  readonly lockInPill: Locator;
  readonly lastConversation: Locator;
  readonly otherPractice: Locator;
  readonly retell: Locator;
  readonly mockInterview: Locator;
  readonly rolePlays: Locator;
  readonly rehearse: Locator;
  private readonly continueButton: Locator;

  constructor(private readonly page: Page) {
    this.heading = page.getByRole('heading', { name: /^Good (morning|afternoon|evening)(, .+)?$/ });
    this.startButton = page.getByRole('button', { name: 'Talk to Eva' });
    this.chatButton = page.getByRole('button', { name: 'Chat with Eva' });
    this.tryAgainButton = page.getByRole('button', { name: 'Try again' });
    this.openConversation = page.getByRole('region', { name: 'Open conversation' });
    this.warmupSwitch = page.getByRole('switch', { name: /^Warm up with/ });
    this.skipWarmupButton = page.getByRole('button', { name: 'Skip and start conversation' });
    this.retryFinishButton = page.getByRole('button', { name: 'Retry finish' });
    this.emptyWarmupHeading = page.getByRole('heading', { name: 'Nothing to review right now' });
    this.summary = page.getByText(/^(Speak|Text chat|Write, then speak) · .+ · .+$/);
    this.changeButton = page.getByRole('button', { name: /^(Change|Done)$/ });
    this.changePanel = page.getByRole('region', { name: 'Change what you practise' });
    this.lockInPill = page.getByRole('button', { name: /not locked in yet/ });
    this.lastConversation = page.getByText(/^Last: /);
    this.otherPractice = page.getByRole('region', { name: /^Other practice/ });
    this.retell = page.getByRole('region', { name: 'Retell 4/3/2' });
    this.mockInterview = page.getByRole('region', { name: 'Mock interview' });
    this.rolePlays = page.getByRole('region', { name: 'Work role-plays' });
    this.rehearse = page.getByRole('region', { name: 'Rehearse', exact: true });
    this.topicField = page.getByLabel('What would you like to talk about?');
    this.continueButton = page.getByRole('button', { name: 'Continue', exact: true });
  }

  async openChange(): Promise<void> {
    if ((await this.changeButton.getAttribute('aria-expanded')) !== 'true') {
      await this.changeButton.click();
    }
  }

  async closeChange(): Promise<void> {
    if ((await this.changeButton.getAttribute('aria-expanded')) === 'true') {
      await this.changeButton.click();
    }
  }

  async chooseTopic(label: string): Promise<void> {
    await this.pick(label);
  }

  async chooseFreeTopic(): Promise<void> {
    await this.pick('Free topic');
  }

  async describeTopic(subject: string): Promise<void> {
    await this.topicField.fill(subject);
  }

  async chooseNoLimit(): Promise<void> {
    await this.pick('No limit');
  }

  async chooseLength(minutes: 5 | 10 | 15): Promise<void> {
    await this.pick(`${minutes} min`);
  }

  async chooseTextChat(): Promise<void> {
    await this.pick('Text chat');
  }

  async chooseWriteThenSpeak(): Promise<void> {
    await this.pick('Write, then speak');
  }

  async chooseWarmupFirst(): Promise<void> {
    await this.warmupSwitch.click();
  }

  async randomTopic(): Promise<void> {
    await this.openChange();
    await this.changePanel.getByRole('button', { name: 'Random topic' }).click();
  }

  async start(): Promise<void> {
    await this.startButton.click();
  }

  async startWriting(): Promise<void> {
    await this.page.getByRole('button', { name: 'Write to Eva' }).click();
  }

  async startTextChat(): Promise<void> {
    await this.page.getByRole('button', { name: 'Chat with Eva' }).click();
  }

  async openLastDebrief(): Promise<void> {
    await this.page.getByRole('button', { name: 'Open its Debrief' }).click();
  }

  async seeAllConversations(): Promise<void> {
    await this.page.getByRole('button', { name: 'See all' }).click();
  }

  async openRetell(): Promise<void> {
    await this.retell.getByRole('button', { name: 'Open Retell 4/3/2' }).click();
  }

  async openRehearse(): Promise<void> {
    await this.rehearse.getByRole('button', { name: 'Open Rehearse' }).click();
  }

  async startInterview(kind: 'HR' | 'Behavioural' | 'Technical'): Promise<void> {
    await this.mockInterview.getByRole('button', { name: kind }).click();
  }

  async startRolePlay(
    kind: 'Standup' | 'Architecture' | 'Estimate' | 'Incident' | 'Small talk',
  ): Promise<void> {
    await this.rolePlays.getByRole('button', { name: kind }).click();
  }

  async continueSession(): Promise<void> {
    await this.continueButton.click();
  }

  async tryAgain(): Promise<void> {
    await this.tryAgainButton.click();
  }

  async skipWarmup(): Promise<void> {
    await this.skipWarmupButton.click();
  }

  async retryFinish(): Promise<void> {
    await this.retryFinishButton.click();
  }

  private async pick(label: string): Promise<void> {
    await this.openChange();
    await this.changePanel.getByRole('button', { name: label, exact: true }).click();
  }
}
