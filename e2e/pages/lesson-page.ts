import { expect, type Locator, type Page } from '@playwright/test';

const CAPTURE_BUFFER_MS = 350;

export class LessonPage {
  readonly card: Locator;
  readonly startLesson: Locator;
  readonly continueLesson: Locator;
  readonly seeResult: Locator;
  readonly controls: Locator;
  readonly skipStep: Locator;
  readonly nextStep: Locator;
  readonly finishLater: Locator;
  readonly strip: Locator;
  readonly talkStep: Locator;
  readonly talkToEva: Locator;
  readonly retellHeading: Locator;
  readonly retellPrompt: Locator;
  readonly beginRound: Locator;
  readonly retellResult: Locator;
  readonly retellNext: Locator;
  readonly result: Locator;
  readonly resultDone: Locator;
  readonly beforeAndAfter: Locator;
  readonly backTomorrow: Locator;
  readonly openDebrief: Locator;
  readonly lockInWaiting: Locator;
  readonly lockInEmpty: Locator;
  readonly fixCard: Locator;
  readonly fixField: Locator;
  readonly fixCheck: Locator;
  readonly fixShowMe: Locator;
  readonly sayAloud: Locator;
  readonly stopRecording: Locator;
  readonly fixNext: Locator;
  readonly nothingToFix: Locator;
  readonly debrief: Locator;
  readonly debriefStatus: Locator;
  readonly mainFixes: Locator;
  readonly allAnswers: Locator;
  readonly backToFixes: Locator;
  readonly debriefLockIn: Locator;
  readonly debriefNext: Locator;

  constructor(readonly page: Page) {
    this.card = page.getByRole('region', { name: 'Lesson of the day' });
    this.startLesson = this.card.getByRole('button', { name: 'Start lesson' });
    this.continueLesson = this.card.getByRole('button', { name: 'Continue lesson' });
    this.seeResult = this.card.getByRole('button', { name: 'See result' });
    this.controls = page.getByRole('navigation', { name: 'Lesson controls' });
    this.skipStep = this.controls.getByRole('button', { name: 'Skip this step' });
    this.nextStep = this.controls.getByRole('button', { name: 'Next step' });
    this.finishLater = this.controls.getByRole('button', { name: 'Finish later' });
    this.strip = page.getByRole('list', { name: 'Lesson steps' });
    this.talkStep = page.getByRole('region', { name: 'Talk step' });
    this.talkToEva = this.talkStep.getByRole('button', { name: 'Talk to Eva' });
    this.retellHeading = page.getByRole('heading', { name: 'Say it again' });
    this.retellPrompt = page.getByRole('region', { name: 'Your story' });
    this.beginRound = page.getByRole('button', { name: 'Begin round 1' });
    this.retellResult = page.getByRole('region', { name: 'Retelling result' });
    this.retellNext = this.retellResult.getByRole('button', { name: 'Next', exact: true });
    this.result = page.getByRole('region', { name: 'Lesson result' });
    this.beforeAndAfter = this.result.getByRole('region', { name: 'Before and after' });
    this.backTomorrow = this.result.getByRole('region', { name: 'Back tomorrow' });
    this.resultDone = this.result.getByRole('button', { name: 'Done', exact: true });
    this.openDebrief = this.result.getByRole('button', { name: 'Open its Debrief' });
    this.lockInWaiting = page.getByText(
      'Eva is still reviewing your answers. Lock it in opens when the Debrief is ready.',
    );
    this.lockInEmpty = page.getByText('Nothing to lock in from this conversation.');
    this.fixCard = page.getByRole('region', { name: 'Fix yesterday', exact: true });
    this.fixField = this.fixCard.getByRole('textbox', { name: 'Your corrected sentence' });
    this.fixCheck = this.fixCard.getByRole('button', { name: 'Check', exact: true });
    this.fixShowMe = this.fixCard.getByRole('button', { name: 'Show me', exact: true });
    this.sayAloud = this.fixCard.getByRole('button', { name: 'Say it aloud', exact: true });
    this.stopRecording = this.fixCard.getByRole('button', { name: 'Stop recording' });
    this.fixNext = this.fixCard.getByRole('button', { name: 'Next', exact: true });
    this.debrief = page.getByRole('region', { name: 'Lesson Debrief' });
    this.debriefStatus = this.debrief.getByRole('status').first();
    this.mainFixes = this.debrief.getByRole('list', { name: 'Main fixes' });
    this.allAnswers = this.debrief.getByRole('button', { name: /^All answers/ });
    this.backToFixes = page.getByRole('button', { name: '← Three fixes' });
    this.debriefLockIn = this.debrief.getByRole('button', { name: 'Lock it in', exact: true });
    this.debriefNext = this.debrief.getByRole('button', { name: 'Next', exact: true });
    this.nothingToFix = page.getByText(
      'Nothing to fix from earlier days. Your mistakes are on schedule.',
    );
  }

  mainFix(number: number): Locator {
    return this.mainFixes.getByRole('region', { name: `Fix ${number}` });
  }

  async fix(sentence: string): Promise<void> {
    await this.fixField.fill(sentence);
    await this.fixCheck.click();
  }

  async sayItAloud(): Promise<void> {
    await this.sayAloud.click();
    await expect(this.stopRecording).toBeEnabled();
    await this.page.waitForTimeout(CAPTURE_BUFFER_MS);
    await this.stopRecording.click();
  }

  step(label: string): Locator {
    return this.strip.getByRole('listitem').filter({ hasText: label });
  }

  heardFix(corrected: string): Locator {
    return this.beforeAndAfter.getByRole('listitem').filter({ hasText: corrected });
  }

  row(label: string): Locator {
    return this.result.getByRole('listitem').filter({ hasText: label });
  }
}
