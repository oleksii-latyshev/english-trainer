import { useAtomValue } from '@effect/atom-react';
import { useEffect } from 'react';
import { platformWordingAtom } from '@/core/platform';
import { AiProviderSettings } from '@/features/ai-provider';
import { ApiUsageSettings } from '@/features/api-usage';
import { AppearanceSettings } from '@/features/appearance';
import { CheckInSettings } from '@/features/check-in-settings';
import { ClaudeLoginNotice } from '@/features/claude-login';
import { ConversationFlowSettings } from '@/features/conversation-flow-settings';
import { GeminiKeyField } from '@/features/gemini-key';
import { Glossary } from '@/features/glossary';
import { MicrophoneSettings } from '@/features/microphone-settings';
import { NotionSettings } from '@/features/notion-export';
import { AboutYou } from '@/features/personal-profile';
import { PrivacySettings } from '@/features/privacy';
import { SetupDetails } from '@/features/setup-details';
import { SpeechRecognitionSettings } from '@/features/speech-recognition-settings';
import { PermissionsSettings } from '@/features/system-permissions';
import { TranslationSettings } from '@/features/translation-settings';
import { SystemVoices, VoiceSettings } from '@/features/voice-settings';
import { WordCaptureSettings } from '@/features/word-capture-settings';
import { GroupCard } from '@/shared/ui/group-card';
import { EvaLink } from './eva-link';
import type { SettingsScreenProps } from './types';

export function SettingsScreen({
  focusedSection,
  isPracticeCapturing,
  setupDisabledReason,
  systemVoices,
  onBeforeRecord,
  onOpenEva,
  onRunSetupAgain,
}: SettingsScreenProps) {
  const { thisDevice } = useAtomValue(platformWordingAtom);
  useEffect(() => {
    if (focusedSection) document.getElementById(focusedSection)?.scrollIntoView({ block: 'start' });
  }, [focusedSection]);

  return (
    <div className="mx-auto flex max-w-205 flex-col gap-5">
      <header className="flex flex-col gap-1">
        <h1 className="text-3xl font-bold tracking-tight">Settings</h1>
        <p className="text-muted">
          Everything stays on {thisDevice} unless a section says otherwise.
        </p>
      </header>
      <MicrophoneSettings
        isDeviceFocused={focusedSection === 'microphone'}
        isPracticeCapturing={isPracticeCapturing}
        onBeforeRecord={onBeforeRecord}
      />
      <GroupCard id="ai" title="Conversation AI">
        <AiProviderSettings geminiKeyField={<GeminiKeyField />} />
      </GroupCard>
      <VoiceSettings systemVoices={<SystemVoices {...systemVoices} />} />
      <SpeechRecognitionSettings isPracticeCapturing={isPracticeCapturing} />
      <EvaLink onOpen={onOpenEva} />
      <ConversationFlowSettings />
      <CheckInSettings />
      <WordCaptureSettings />
      <TranslationSettings />
      <GroupCard id="personalisation" title="Personalisation">
        <AboutYou />
        <Glossary />
      </GroupCard>
      <NotionSettings />
      <PermissionsSettings />
      <PrivacySettings />
      <GroupCard id="usage" title="Usage">
        <ApiUsageSettings />
      </GroupCard>
      <AppearanceSettings />
      <ClaudeLoginNotice />
      <SetupDetails onRunSetupAgain={onRunSetupAgain} setupDisabledReason={setupDisabledReason} />
    </div>
  );
}
