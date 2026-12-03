import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import type { PracticeSelection } from '../../types';
import { LengthChoice } from '../length-choice';
import { ModeChoice } from '../mode-choice';
import { TopicChoice } from '../topic-choice';

type Props = {
  id: string;
  selection: PracticeSelection;
  disabled: boolean;
  onChange: (change: Partial<PracticeSelection>) => void;
  onRandom: () => void;
};

export function ChangePanel({ id, selection, disabled, onChange, onRandom }: Props) {
  return (
    <GlassPanel
      aria-label="Change what you practise"
      className="flex w-full flex-col gap-4 p-5"
      id={id}
    >
      <ModeChoice
        disabled={disabled}
        onChange={(mode) => onChange({ mode })}
        value={selection.mode}
      />
      <TopicChoice disabled={disabled} onChange={onChange} selection={selection} />
      <LengthChoice
        disabled={disabled}
        onChange={(duration) => onChange({ duration })}
        value={selection.duration}
      />
      <Button className="self-start" disabled={disabled} onClick={onRandom} size="sm" tone="quiet">
        Random topic
      </Button>
    </GlassPanel>
  );
}
