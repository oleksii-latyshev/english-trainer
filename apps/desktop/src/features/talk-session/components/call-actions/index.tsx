import { useAtomValue } from '@effect/atom-react';
import { Mic, MicOff, PhoneOff } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { Tooltip } from '@/shared/ui/tooltip';
import { isActionBlockedAtom, pauseAtom } from '../../model/header-atoms';
import { useSessionCommands } from '../../model/use-session';

export function MuteButton() {
  const pause = useAtomValue(pauseAtom);
  const commands = useSessionCommands();
  if (pause.isPaused) {
    return (
      <Button
        className="border-warn-line bg-warn-soft w-36"
        onClick={commands.resumeMicrophone}
        size="lg"
        tone="secondary"
      >
        <MicOff aria-hidden="true" />
        Unmute
      </Button>
    );
  }
  const button = (
    <Button
      className="w-36"
      disabled={pause.disabledReason !== undefined}
      onClick={commands.pauseMicrophone}
      size="lg"
      tone="secondary"
    >
      <Mic aria-hidden="true" />
      Mute
    </Button>
  );
  if (pause.disabledReason === undefined) return button;
  return <Tooltip content={pause.disabledReason}>{button}</Tooltip>;
}

type EndCallProps = {
  isFinishing: boolean;
  isFinishBlocked: boolean;
};

export function EndCallButton({ isFinishing, isFinishBlocked }: EndCallProps) {
  const isBlocked = useAtomValue(isActionBlockedAtom);
  const commands = useSessionCommands();
  return (
    <Button
      disabled={isBlocked || isFinishBlocked}
      onClick={commands.finish}
      size="lg"
      tone="danger"
    >
      <PhoneOff aria-hidden="true" />
      {isFinishing ? 'Finishing…' : 'End call'}
    </Button>
  );
}
