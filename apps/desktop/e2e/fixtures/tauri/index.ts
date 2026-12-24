import type { Page } from '@playwright/test';
import { type AiSettingsOptions, installAiSettings } from './ai-settings';
import { installBase } from './base';
import { CheckInBackend } from './check-in';
import { ClaudeLoginBackend } from './claude-login';
import { CoachingBackend } from './coaching';
import { CorrectionBackend } from './correction';
import { CrutchBackend } from './crutch';
import { DailyPhrasesBackend } from './daily-phrases';
import { EvaGrowthBackend } from './eva-growth';
import type { IpcCall } from './harness';
import { HistoryBackend } from './history';
import { InterviewBackend } from './interview';
import { LessonBackend } from './lesson';
import { LiveReviewBackend } from './live-review';
import { LockInBackend } from './lock-in';
import { MemoryBackend } from './memory';
import { MistakeRunBackend } from './mistake-run';
import { MistakesBackend } from './mistakes';
import { ModelAnswerBackend } from './model-answer';
import { NaturalVoiceBackend } from './natural-voice';
import { PersonalProfileBackend } from './personal-profile';
import { PhraseDrillBackend } from './phrase-drill';
import { PlannerBackend } from './planner';
import { PlatformBackend } from './platform';
import { ProgressBackend } from './progress';
import { RescueBackend } from './rescue';
import { RetellBackend } from './retell';
import { ReviewBackend } from './review-backend';
import { RolePlayBackend } from './role-play';
import { SayBetterBackend } from './say-better';
import { SelfFixBackend } from './self-fix';
import { SessionBackend } from './session';
import { SpeakingActivityBackend } from './speaking-activity';
import { SpeechBackend } from './speech';
import { installSpeechSettings, type SpeechSettingsOptions } from './speech-settings';
import { SpokenRecallBackend } from './spoken-recall';
import { StreamingBackend } from './streaming';
import { SystemPermissionsBackend } from './system-permissions';
import { installTextTools } from './text-tools';
import { TranslationBackend } from './translation';
import { VoiceModelBackend } from './voice-model';
import { WordCaptureBackend } from './word-capture';
import { WorkWritingBackend } from './work-writing';
import { WrapupBackend } from './wrapup';

export class FakeBackend {
  readonly session: SessionBackend;
  readonly checkIn: CheckInBackend;
  readonly memory: MemoryBackend;
  readonly mistakes: MistakesBackend;
  readonly mistakeRun: MistakeRunBackend;
  readonly lockIn: LockInBackend;
  readonly selfFix: SelfFixBackend;
  readonly crutch: CrutchBackend;
  readonly sayBetter: SayBetterBackend;
  readonly phraseDrill: PhraseDrillBackend;
  readonly activity: SpeakingActivityBackend;
  readonly growth: EvaGrowthBackend;
  readonly progress: ProgressBackend;
  readonly profile: PersonalProfileBackend;
  readonly speech: SpeechBackend;
  readonly translation: TranslationBackend;
  readonly planner: PlannerBackend;
  readonly review: ReviewBackend;
  readonly liveReview: LiveReviewBackend;
  readonly wrapup: WrapupBackend;
  readonly history: HistoryBackend;
  readonly coaching: CoachingBackend;
  readonly spokenRecall: SpokenRecallBackend;
  readonly streaming: StreamingBackend;
  readonly rescue: RescueBackend;
  readonly correction: CorrectionBackend;
  readonly retell: RetellBackend;
  readonly lesson: LessonBackend;
  readonly dailyPhrases: DailyPhrasesBackend;
  readonly workWriting: WorkWritingBackend;
  readonly modelAnswer: ModelAnswerBackend;
  readonly interview: InterviewBackend;
  readonly rolePlay: RolePlayBackend;
  readonly naturalVoice: NaturalVoiceBackend;
  readonly voiceModel: VoiceModelBackend;
  readonly platform: PlatformBackend;
  readonly claudeLogin: ClaudeLoginBackend;
  readonly systemPermissions: SystemPermissionsBackend;
  readonly wordCapture: WordCaptureBackend;
  aiSettingsSeed: AiSettingsOptions = {};
  speechSettingsSeed: SpeechSettingsOptions | null = null;
  private installed = false;
  private tolerateUnhandledCommands = false;

  constructor(private readonly page: Page) {
    this.session = new SessionBackend(page);
    this.checkIn = new CheckInBackend(page);
    this.memory = new MemoryBackend(page);
    this.mistakes = new MistakesBackend(page);
    this.mistakeRun = new MistakeRunBackend(page);
    this.lockIn = new LockInBackend(page);
    this.selfFix = new SelfFixBackend(page);
    this.crutch = new CrutchBackend(page);
    this.sayBetter = new SayBetterBackend(page);
    this.phraseDrill = new PhraseDrillBackend(page);
    this.activity = new SpeakingActivityBackend(page);
    this.growth = new EvaGrowthBackend(page);
    this.progress = new ProgressBackend(page);
    this.profile = new PersonalProfileBackend(page);
    this.speech = new SpeechBackend(page);
    this.translation = new TranslationBackend(page);
    this.planner = new PlannerBackend(page);
    this.review = new ReviewBackend(page);
    this.liveReview = new LiveReviewBackend(page);
    this.wrapup = new WrapupBackend(page);
    this.history = new HistoryBackend(page);
    this.coaching = new CoachingBackend(page);
    this.spokenRecall = new SpokenRecallBackend(page);
    this.streaming = new StreamingBackend(page);
    this.rescue = new RescueBackend(page);
    this.correction = new CorrectionBackend(page);
    this.retell = new RetellBackend(page);
    this.lesson = new LessonBackend(page);
    this.dailyPhrases = new DailyPhrasesBackend(page, this.lesson);
    this.workWriting = new WorkWritingBackend(page);
    this.modelAnswer = new ModelAnswerBackend(page);
    this.interview = new InterviewBackend(page);
    this.rolePlay = new RolePlayBackend(page);
    this.naturalVoice = new NaturalVoiceBackend(page);
    this.voiceModel = new VoiceModelBackend(page);
    this.platform = new PlatformBackend(page);
    this.claudeLogin = new ClaudeLoginBackend(page);
    this.systemPermissions = new SystemPermissionsBackend(page);
    this.wordCapture = new WordCaptureBackend(page);
  }

  async install(): Promise<void> {
    if (this.installed) return;
    this.installed = true;
    if (this.liveReview.enabled) {
      this.review.withDuePhrase();
      if (this.liveReview.silentAudio) this.review.withSilentAudio();
    }
    if (this.review.enabled) this.memory.with(this.review.memory);
    await installBase(this.page, {
      activeSession: this.session.open,
      dialogue: this.session.openDialogue,
      failNextStart: this.session.failsNextStart,
      failNextSend: this.session.failsNextSend,
      failNextTransition: this.session.failsNextTransition,
      failNextMistakePractice: this.memory.failsNextMistakePractice,
      mistakePreparationDelayMs: this.memory.mistakePreparationDelayMs,
      learningMemory: this.memory.view,
      translation: this.translation.seed,
      planner: this.planner.seed,
    });
    await this.memory.install();
    await this.mistakes.install();
    await this.mistakeRun.install();
    await this.sayBetter.install();
    await this.activity.install();
    await this.growth.install();
    await this.progress.install();
    await this.profile.install();
    await this.review.install();
    await this.liveReview.install();
    await this.history.install();
    await this.wrapup.install();
    await this.coaching.install();
    await installTextTools(this.page);
    await this.lockIn.install();
    await this.selfFix.install();
    await this.crutch.install();
    await this.phraseDrill.install();
    await this.spokenRecall.install();
    await this.streaming.install();
    await this.rescue.install();
    await this.correction.install();
    await this.retell.install();
    await this.lesson.install();
    await this.dailyPhrases.install();
    await this.workWriting.install();
    await this.modelAnswer.install();
    await this.interview.install();
    await this.rolePlay.install();
    await this.naturalVoice.install();
    await this.voiceModel.install();
    await this.speech.install();
    await this.platform.install();
    await this.claudeLogin.install();
    await this.systemPermissions.install();
    await this.checkIn.install();
    await this.wordCapture.install();
    await installAiSettings(this.page, this.aiSettingsSeed);
    if (this.speechSettingsSeed) await installSpeechSettings(this.page, this.speechSettingsSeed);
  }

  async calls(command?: string): Promise<IpcCall[]> {
    const calls = await this.page.evaluate(() => window.__ET_HARNESS__.calls);
    return command ? calls.filter((call) => call.command === command) : calls;
  }

  async unhandledCommandErrors(): Promise<string[]> {
    if (!this.installed) return [];
    return this.page.evaluate(() => window.__ET_HARNESS__.errors);
  }

  expectUnhandledCommands(): void {
    this.tolerateUnhandledCommands = true;
  }

  get toleratesUnhandledCommands(): boolean {
    return this.tolerateUnhandledCommands;
  }

  invokeUnknownCommand(command: string): Promise<string> {
    return this.page.evaluate(async (name) => {
      try {
        await window.__TAURI_INTERNALS__.invoke(name, {});
        return 'resolved';
      } catch (cause) {
        return cause instanceof Error ? cause.message : String(cause);
      }
    }, command);
  }
}
