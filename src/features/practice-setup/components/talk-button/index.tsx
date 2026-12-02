import { Keyboard, Mic, PenLine } from 'lucide-react';
import { useId } from 'react';
import { RecordButton } from '@/shared/ui/record-button';
import { startLabel } from '../../helpers/start-label';
import type { PracticeMode, StartStatus } from '../../types';

type Props = {
  mode: PracticeMode;
  status: StartStatus;
  canStart: boolean;
  onStart: () => void;
};

const MODE_ICONS = {
  voice: Mic,
  text_chat: Keyboard,
  write_then_speak: PenLine,
} as const;

export function TalkButton({ mode, status, canStart, onStart }: Props) {
  const id = useId();
  const Icon = MODE_ICONS[mode];
  return (
    <div className="flex flex-col items-center gap-3">
      <RecordButton
        disabled={status !== 'ready' || !canStart}
        id={id}
        onClick={onStart}
        size="hero"
        state="invite"
      >
        <Icon aria-hidden="true" strokeWidth={1.8} />
      </RecordButton>
      <label className="text-body cursor-pointer font-semibold" htmlFor={id}>
        {startLabel(mode, status)}
      </label>
    </div>
  );
}
