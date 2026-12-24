import type { SessionDetails } from '@/core/practice-session';
import { useTurn } from '@/features/talk-composer';
import { CaptionsToggle } from '@/features/talk-dialogue';
import { EndCallButton, MuteButton } from '@/features/talk-session';
import { TypeWordButton } from '@/features/word-help';
import { canTypeWord } from '../../helpers/availability';
import type { TalkGuards } from '../../model/use-talk-guards';

type Props = {
  session: SessionDetails;
  guards: TalkGuards;
  isFinishing: boolean;
};

export function CallControls({ session, guards, isFinishing }: Props) {
  const { state } = useTurn();
  const isOccupied = guards.isRecalling || guards.isRetrying;
  return (
    <fieldset
      aria-label="Call controls"
      className="border-line bg-surface shadow-overlay backdrop-blur-glass m-0 flex min-w-0 shrink-0 flex-wrap justify-center gap-2 rounded-full border p-2.5 backdrop-saturate-170"
    >
      <MuteButton />
      <CaptionsToggle />
      <TypeWordButton isDisabled={!canTypeWord(session, state.tag, isOccupied)} />
      <EndCallButton isFinishBlocked={guards.isRecalling} isFinishing={isFinishing} />
    </fieldset>
  );
}
