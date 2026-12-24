import { useAtomValue } from '@effect/atom-react';
import type { ReactNode } from 'react';
import { Kbd } from '@/shared/ui/kbd';
import { changeDraft, sendDraft } from '../../model/commands';
import { useComposerRegistry } from '../../model/use-composer';
import { useComposerView } from '../../model/use-composer-view';
import { isAudioStageAtom } from '../../model/view-atoms';
import { DraftField } from '../draft-field';
import { MicRow } from '../mic-row';
import { TurnActions } from '../turn-actions';
import { TurnNotice } from '../turn-notice';

type Props = {
  onOpenSettings: () => void;
  onChooseMicrophone: () => void;
  lockedReason?: string;
  helpSlot?: ReactNode;
  rescueSlot?: ReactNode;
};

export function Composer({
  onOpenSettings,
  onChooseMicrophone,
  lockedReason,
  helpSlot,
  rescueSlot,
}: Props) {
  const registry = useComposerRegistry();
  const view = useComposerView();
  const { state, draft, isSending, interaction, isLocked, isBusy, isEditing, label } = view;
  const isAudioStage = useAtomValue(isAudioStageAtom);
  return (
    <div className="mx-auto flex w-full max-w-205 shrink-0 flex-col gap-2.5 px-6 pb-4">
      {helpSlot && <div className="max-h-44 overflow-y-auto">{helpSlot}</div>}
      <section
        aria-label="Answer composer"
        className="rounded-card border-line bg-surface shadow-overlay backdrop-blur-glass data-live:border-accent-line flex flex-col gap-3 border px-4 py-3 backdrop-saturate-170"
        data-live={state.tag === 'listening' || state.tag === 'auto-listen' || undefined}
      >
        <TurnNotice onChooseMicrophone={onChooseMicrophone} onOpenSettings={onOpenSettings} />
        {isEditing && (
          <DraftField
            isDisabled={isLocked || isBusy || isSending}
            label={label}
            onChange={(value) => changeDraft(registry, value)}
            onSend={() => sendDraft(registry)}
            shouldFocus={view.isTyping}
            value={draft.text}
          />
        )}
        <div className="flex flex-wrap items-center gap-3.5">
          {interaction !== 'writing' && <MicRow rescueSlot={rescueSlot} />}
          <TurnActions
            canTypeInstead={view.canTypeInstead}
            draft={draft.text}
            interaction={interaction}
            isEditing={isEditing}
            isSending={isSending}
            onTypeInstead={view.startTyping}
            state={state}
          />
        </div>
        {isLocked && lockedReason && (
          <p className="text-caption text-muted leading-copy m-0" role="status">
            {lockedReason}
          </p>
        )}
      </section>
      {isAudioStage && !isEditing && (
        <div className="text-caption text-faint flex justify-center gap-4">
          <span className="inline-flex items-center gap-1.5">
            <Kbd>Space</Kbd>
            hold to talk
          </span>
          <span className="inline-flex items-center gap-1.5">
            <Kbd>Esc</Kbd>
            cancel / stop Eva
          </span>
        </div>
      )}
    </div>
  );
}
