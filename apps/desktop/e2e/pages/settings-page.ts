import type { Locator, Page } from '@playwright/test';
import { VoiceDownload } from '../components/voice-download';

export class SettingsPage {
  readonly voices: Locator;
  readonly voiceDownload: VoiceDownload;
  readonly unavailableNotice: Locator;
  readonly notDownloadedNotice: Locator;
  readonly nativeLanguage: Locator;
  readonly statusFailure: Locator;
  readonly runTestButton: Locator;
  readonly usageHeading: Locator;
  readonly microphone: Locator;
  readonly speech: Locator;
  readonly modelDownloadButton: Locator;
  readonly modelDownloadDialog: Locator;
  readonly modelDownloadProgress: Locator;
  readonly showGrowth: Locator;
  readonly nameField: Locator;
  readonly nudgeMe: Locator;
  readonly planningPause: Locator;
  readonly listenAutomatically: Locator;
  readonly onlyWeekdays: Locator;
  readonly askAboutTheApp: Locator;
  readonly quietFrom: Locator;
  readonly quietTo: Locator;
  readonly showAsCard: Locator;
  readonly saveWords: Locator;
  readonly changeShortcut: Locator;
  readonly currentShortcut: Locator;
  readonly notionToken: Locator;
  readonly connectNotion: Locator;
  readonly disconnectNotion: Locator;
  readonly syncNotion: Locator;
  readonly notionPage: Locator;
  readonly notionProblem: Locator;

  constructor(private readonly page: Page) {
    this.voiceDownload = new VoiceDownload(page);
    this.notionToken = page.getByLabel('Notion token');
    this.connectNotion = page.getByRole('button', { name: 'Connect', exact: true });
    this.disconnectNotion = page.getByRole('button', { name: 'Disconnect' });
    this.syncNotion = page.getByRole('button', { name: 'Sync now' });
    this.notionPage = page.getByText('Page: English');
    this.notionProblem = page.getByRole('alert').filter({ hasText: 'Notion token' });
    this.planningPause = page.getByRole('switch', { name: 'Planning pause' });
    this.listenAutomatically = page.getByRole('switch', {
      name: 'Listen automatically after Eva speaks',
    });
    this.nudgeMe = page.getByRole('switch', { name: 'Nudge me' });
    this.showAsCard = page.getByRole('switch', {
      name: 'Show prompts as a card at the top right',
    });
    this.onlyWeekdays = page.getByRole('switch', { name: 'Only on weekdays' });
    this.askAboutTheApp = page.getByRole('switch', { name: 'Ask about the app in front' });
    this.quietFrom = page.getByLabel('Quiet hours from');
    this.quietTo = page.getByLabel('Quiet hours to');
    this.saveWords = page.getByRole('switch', { name: 'Save words from other apps' });
    this.changeShortcut = page.getByRole('button', { name: /^Change$|Press the new shortcut/ });
    this.currentShortcut = page.getByLabel('Current shortcut');
    this.unavailableNotice = page.getByText('Local voice is unavailable. Using system speech.');
    this.notDownloadedNotice = page.getByText(
      "Eva's natural voice is not downloaded yet. Using system speech.",
    );
    this.voices = page.getByRole('radiogroup', { name: "Eva's voice" });
    this.nativeLanguage = page.getByRole('combobox', { name: 'Native language' });
    this.runTestButton = page.getByRole('button', { name: 'Run test' });
    this.microphone = page.getByRole('region', { name: 'Microphone', exact: true });
    this.speech = page.getByRole('region', { name: 'Speech recognition', exact: true });
    this.modelDownloadButton = this.speech.getByRole('button', { name: 'Download', exact: true });
    this.modelDownloadDialog = page.getByRole('alertdialog', {
      name: 'Download the speech model?',
    });
    this.modelDownloadProgress = this.speech.getByRole('progressbar', {
      name: 'Speech model download',
    });
    this.showGrowth = page.getByRole('switch', { name: 'Show growth' });
    this.nameField = page.getByRole('textbox', { name: /^Name/ });
    this.usageHeading = page.getByRole('heading', { name: 'Usage', exact: true });
    this.statusFailure = page.getByText('Translation availability could not be checked. Retry.');
  }

  async saveName(name: string): Promise<void> {
    await this.page.getByRole('button', { name: 'Edit', exact: true }).click();
    await this.nameField.fill(name);
    await this.page.getByRole('button', { name: 'Save profile' }).click();
  }

  async recordShortcut(keys: string): Promise<void> {
    await this.changeShortcut.click();
    await this.changeShortcut.press(keys);
  }

  async openEva(): Promise<void> {
    await this.page.getByRole('button', { name: 'Eva', exact: true }).click();
  }

  speed(label: string): Locator {
    return this.page.getByRole('button', { name: label, exact: true });
  }

  voice(name: string): Locator {
    return this.voices.getByRole('radio', { name: new RegExp(`^${name}`) });
  }

  sampleButton(name: string): Locator {
    return this.page.getByRole('button', { name: `Play ${name} sample`, exact: true });
  }

  async chooseVoice(name: string): Promise<void> {
    await this.voice(name).click();
  }

  async chooseSpeed(label: string): Promise<void> {
    await this.speed(label).click();
  }

  async playSample(name: string): Promise<void> {
    await this.sampleButton(name).click();
  }

  async chooseNativeLanguage(name: string): Promise<void> {
    await this.chooseFromSelect('Native language', name);
  }

  provider(name: string): Locator {
    return this.page.getByRole('radio', { name });
  }

  async chooseProvider(name: string): Promise<void> {
    await this.provider(name).click({ force: true });
  }

  async chooseFromSelect(label: string, option: string): Promise<void> {
    await this.page.getByRole('combobox', { name: label, exact: true }).click();
    await this.page.getByRole('option', { name: option }).click();
  }

  modelChoice(): Locator {
    return this.speech.getByRole('combobox', { name: 'Model', exact: true });
  }

  async recordMicrophoneCheck(): Promise<void> {
    await this.microphone.getByRole('button', { name: 'Record' }).click();
  }

  async finishModelDownload(): Promise<void> {
    await this.page.evaluate(() => window.__ET_MODEL_DOWNLOAD__?.finish());
  }

  howOften(option: string): Locator {
    return howOftenGroup(this.page).getByRole('button', { name: option });
  }

  async toggleSwitch(label: string): Promise<void> {
    await this.page.getByRole('switch', { name: label }).click();
  }

  async runTest(): Promise<void> {
    await this.runTestButton.click();
  }
}

function howOftenGroup(page: Page): Locator {
  return page.getByRole('group', { name: 'How often' });
}
