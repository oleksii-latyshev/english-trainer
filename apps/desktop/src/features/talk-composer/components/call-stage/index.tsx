import { useAtomValue } from '@effect/atom-react';
import { evaStageAtom } from '@/core/eva-growth';
import { canVoiceInterruptAtom, micLevelAtom } from '@/core/practice-turn';
import { Eva } from '@/shared/ui/eva';
import { callStatus } from '../../helpers/call-status';
import { evaMoodFor } from '../../helpers/turn-state';
import { useTurn } from '../../model/use-composer';
import { flowSignalsAtom, isComposingAtom } from '../../model/view-atoms';

type Props = {
  isWaitingForWord: boolean;
  isHelpOpen: boolean;
};

export function CallStage({ isWaitingForWord, isHelpOpen }: Props) {
  const { state, presentation } = useTurn();
  const stage = useAtomValue(evaStageAtom);
  const flow = useAtomValue(flowSignalsAtom);
  const audioLevel = useAtomValue(micLevelAtom);
  const canCutIn = useAtomValue(canVoiceInterruptAtom);
  const isComposing = useAtomValue(isComposingAtom);
  const isCrowded = isComposing || isHelpOpen || isWaitingForWord;
  const status = callStatus(state, presentation, { isWaitingForWord, canCutIn });
  return (
    <aside aria-label="Eva" className="flex shrink-0 flex-col items-center gap-2">
      <div
        className={`[&_svg]:h-auto ${isCrowded ? 'short:[&_svg]:w-40 squat:[&_svg]:w-24' : 'short:[&_svg]:w-56 squat:[&_svg]:w-36'}`}
      >
        <Eva
          audioLevel={audioLevel}
          label={`Eva, ${status.toLowerCase()}`}
          mood={evaMoodFor(state, flow, { isHelpOpen })}
          size={280}
          stage={stage}
        />
      </div>
      <div role="status">
        <h2 className="text-accent-text m-0 text-lg font-semibold">{status}</h2>
      </div>
    </aside>
  );
}
