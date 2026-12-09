import type { Locator, Page } from '@playwright/test';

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
  readonly openDebrief: Locator;
  readonly lockInWaiting: Locator;
  readonly lockInEmpty: Locator;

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
    this.retellHeading = page.getByRole('heading', { name: 'Tell it again' });
    this.retellPrompt = page.getByRole('region', { name: 'Your story' });
    this.beginRound = page.getByRole('button', { name: 'Begin round 1' });
    this.retellResult = page.getByRole('region', { name: 'Retelling result' });
    this.retellNext = this.retellResult.getByRole('button', { name: 'Next', exact: true });
    this.result = page.getByRole('region', { name: 'Lesson result' });
    this.resultDone = this.result.getByRole('button', { name: 'Done', exact: true });
    this.openDebrief = this.result.getByRole('button', { name: 'Open its Debrief' });
    this.lockInWaiting = page.getByText(
      'Eva is still reviewing your answers. Lock it in opens when the Debrief is ready.',
    );
    this.lockInEmpty = page.getByText('Nothing to lock in from this conversation.');
  }

  step(label: string): Locator {
    return this.strip.getByRole('listitem').filter({ hasText: label });
  }

  row(label: string): Locator {
    return this.result.getByRole('listitem').filter({ hasText: label });
  }
}
