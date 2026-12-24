import { useAtomValue } from '@effect/atom-react';
import { Mic, MicOff, PhoneOff } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { Tooltip } from '@/shared/ui/tooltip';
import { isEndCallBlockedAtom, muteAtom } from '../../model/header-atoms';
import { useSessionCommands } from '../../model/use-session';

export function MuteButton() {
  const mute = useAtomValue(muteAtom);
  const commands = useSessionCommands();
  if (mute.isPaused) {
    return (
      <Button
        className="border-warn-line bg-warn-soft w-36"
        onClick={commands.unmute}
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
      disabled={mute.disabledReason !== undefined}
      onClick={commands.mute}
      size="lg"
      tone="secondary"
    >
      <Mic aria-hidden="true" />
      Mute
    </Button>
  );
  if (mute.disabledReason === undefined) return button;
  return <Tooltip content={mute.disabledReason}>{button}</Tooltip>;
}

type EndCallProps = {
  isFinishing: boolean;
  isFinishBlocked: boolean;
};

export function EndCallButton({ isFinishing, isFinishBlocked }: EndCallProps) {
  const isBlocked = useAtomValue(isEndCallBlockedAtom);
  const commands = useSessionCommands();
  return (
    <Button
      disabled={isBlocked || isFinishBlocked}
      onClick={commands.endCall}
      size="lg"
      tone="danger"
    >
      <PhoneOff aria-hidden="true" />
      {isFinishing ? 'Finishing…' : 'End call'}
    </Button>
  );
}
