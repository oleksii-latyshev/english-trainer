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
  readonly startTalk: Locator;
  readonly planPhrases: Locator;
  readonly planTimer: Locator;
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
  readonly phrasesHeading: Locator;
  readonly earlierHeading: Locator;
  readonly earlierCard: Locator;
  readonly phrasesLine: Locator;
  readonly phrasesSummary: Locator;
  readonly phrasesNext: Locator;
  readonly noPhrases: Locator;
  readonly nextPhrase: Locator;
  readonly startPractising: Locator;
  readonly buildWords: Locator;
  readonly buildPlaced: Locator;
  readonly buildCheck: Locator;
  readonly buildShowMe: Locator;
  readonly phraseNext: Locator;
  readonly typeInstead: Locator;
  readonly recordUse: Locator;
  readonly stopUse: Locator;
  readonly speakInstead: Locator;
  readonly heardUse: Locator;
  readonly useField: Locator;
  readonly useCheck: Locator;
  readonly tryAgain: Locator;
  readonly debrief: Locator;
  readonly debriefStatus: Locator;
  readonly mainFixes: Locator;
  readonly phrasesUsed: Locator;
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
    this.startTalk = this.talkStep.getByRole('button', { name: 'Start now' });
    this.planPhrases = this.talkStep.getByRole('region', { name: 'Phrases of the day' });
    this.planTimer = this.talkStep.getByRole('timer');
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
    this.phrasesHeading = page.getByRole('heading', { name: 'Phrases of the day', level: 1 });
    this.earlierHeading = page.getByRole('heading', { name: 'Back from earlier', level: 1 });
    this.earlierCard = page.getByRole('region', { name: 'Say it in English', exact: true });
    this.phrasesLine = page.getByText(/^Phrase \d+ of \d+ · /);
    this.phrasesSummary = page.getByRole('region', { name: 'Phrases summary' });
    this.phrasesNext = this.phrasesSummary.getByRole('button', { name: /^Next: (Talk|Listen)$/ });
    this.noPhrases = page.getByText('No phrases today');
    this.nextPhrase = page.getByRole('button', { name: 'Next phrase', exact: true });
    this.startPractising = page.getByRole('button', { name: 'Start practising', exact: true });
    this.buildWords = page.getByRole('list', { name: 'Words' });
    this.buildPlaced = page.getByRole('list', { name: 'Your sentence' });
    this.buildCheck = page.getByRole('button', { name: 'Check', exact: true });
    this.buildShowMe = page.getByRole('button', { name: 'Show me', exact: true });
    this.phraseNext = page.getByRole('button', { name: 'Next', exact: true });
    this.typeInstead = page.getByRole('button', { name: 'Type instead' });
    this.recordUse = page.getByRole('button', { name: 'Record answer', exact: true });
    this.stopUse = page.getByRole('button', { name: 'Stop recording', exact: true });
    this.speakInstead = page.getByRole('button', { name: 'Speak instead', exact: true });
    this.heardUse = page.getByRole('textbox', { name: 'What we heard — edit if needed' });
    this.useField = page.getByRole('textbox', { name: 'Your answer' });
    this.useCheck = page.getByRole('button', { name: 'Check', exact: true });
    this.tryAgain = page.getByRole('button', { name: 'Try again', exact: true });
    this.debrief = page.getByRole('region', { name: 'Lesson Debrief' });
    this.debriefStatus = this.debrief.getByRole('status').first();
    this.mainFixes = this.debrief.getByRole('list', { name: 'Main fixes' });
    this.phrasesUsed = this.debrief.getByRole('region', { name: 'Phrases of the day' });
    this.allAnswers = this.debrief.getByRole('button', { name: /^All answers/ });
    this.backToFixes = page.getByRole('button', { name: '← Three fixes' });
    this.debriefLockIn = this.debrief.getByRole('button', { name: 'Lock it in', exact: true });
    this.debriefNext = this.debrief.getByRole('button', { name: 'Next', exact: true });
    this.nothingToFix = page.getByText(
      'Nothing to fix from earlier days. Your mistakes are on schedule.',
    );
  }

  usedPhrase(phrase: string): Locator {
    return this.phrasesUsed.getByRole('listitem').filter({ hasText: phrase });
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

  phraseStage(name: 'Meet' | 'Build' | 'Fill' | 'Use'): Locator {
    return this.page.getByRole('region', { name, exact: true });
  }

  buildTile(word: string): Locator {
    return this.buildWords.getByRole('button', { name: word, exact: true });
  }

  async buildSentence(sentence: string): Promise<void> {
    for (const word of sentence.split(' ')) {
      const name = new RegExp(`^${word}$`, 'i');
      await this.buildWords.getByRole('button', { name }).first().click();
    }
    await this.buildCheck.click();
  }

  async fillGap(text: string): Promise<void> {
    await this.phraseStage('Fill').getByRole('textbox', { name: 'The missing words' }).fill(text);
    await this.buildCheck.click();
  }

  async answerTyped(text: string): Promise<void> {
    if (await this.typeInstead.isVisible()) await this.typeInstead.click();
    await this.useField.fill(text);
    await this.useCheck.click();
  }

  lengthOption(label: string): Locator {
    return this.card
      .getByRole('group', { name: 'Lesson length' })
      .getByRole('button', { name: label });
  }

  step(label: string): Locator {
    return this.strip.getByRole('listitem').filter({ hasText: label });
  }

  heardFix(corrected: string): Locator {
    return this.beforeAndAfter.getByRole('listitem').filter({ hasText: corrected });
  }

  phraseAgain(phrase: string): Locator {
    return this.beforeAndAfter.getByRole('listitem').filter({ hasText: phrase });
  }

  row(label: string): Locator {
    return this.result
      .getByRole('list', { name: 'Steps' })
      .getByRole('listitem')
      .filter({ hasText: label });
  }
}
