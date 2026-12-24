import { useAtomValue } from '@effect/atom-react';
import type { ReactNode } from 'react';
import { conversationFlowAtom } from '@/core/conversation-flow';
import { needsPress } from '../../helpers/call-status';
import { changeDraft, sendDraft } from '../../model/commands';
import { useComposerRegistry } from '../../model/use-composer';
import { useComposerView } from '../../model/use-composer-view';
import { DraftField } from '../draft-field';
import { FlowMenu } from '../flow-menu';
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

export function CallAnswer({
  onOpenSettings,
  onChooseMicrophone,
  lockedReason,
  helpSlot,
  rescueSlot,
}: Props) {
  const registry = useComposerRegistry();
  const view = useComposerView();
  const flow = useAtomValue(conversationFlowAtom);
  const { state, draft, isEditing, isLocked, isBusy } = view;
  const isPressNeeded = needsPress(state, flow);
  return (
    <div className="flex w-full max-w-190 shrink-0 flex-col gap-2.5">
      {helpSlot && <div className="max-h-44 overflow-y-auto">{helpSlot}</div>}
      <TurnNotice onChooseMicrophone={onChooseMicrophone} onOpenSettings={onOpenSettings} />
      {rescueSlot && <div className="flex justify-center *:ml-0">{rescueSlot}</div>}
      {(isEditing || isPressNeeded) && (
        <section
          aria-label="Answer composer"
          className="rounded-card border-line bg-surface shadow-overlay backdrop-blur-glass flex shrink-0 flex-col gap-2 border px-4 py-2 backdrop-saturate-170"
        >
          {isEditing && (
            <DraftField
              isDisabled={isLocked || isBusy || view.isSending}
              label={view.label}
              onChange={(value) => changeDraft(registry, value)}
              onSend={() => sendDraft(registry)}
              shouldFocus={view.isTyping}
              value={draft.text}
            />
          )}
          {isPressNeeded && (
            <div className="flex items-center gap-3.5">
              <MicRow />
            </div>
          )}
        </section>
      )}
      <div className="flex flex-wrap items-center justify-center gap-2 *:ml-0">
        <FlowMenu />
        <TurnActions
          canTypeInstead={view.canTypeInstead}
          draft={draft.text}
          interaction={view.interaction}
          isEditing={isEditing}
          isSending={view.isSending}
          onTypeInstead={view.startTyping}
          state={state}
        />
      </div>
      {isLocked && lockedReason && (
        <p className="text-caption text-muted leading-copy m-0 text-center" role="status">
          {lockedReason}
        </p>
      )}
    </div>
  );
}
