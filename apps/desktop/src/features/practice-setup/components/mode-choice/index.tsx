import { ChoiceChip } from '@/shared/ui/choice-chip';
import { MODE_CHOICES } from '../../constants';
import type { PracticeMode } from '../../types';

type Props = {
  value: PracticeMode;
  onChange: (mode: PracticeMode) => void;
  disabled: boolean;
};

export function ModeChoice({ value, onChange, disabled }: Props) {
  return (
    <fieldset className="flex min-w-0 flex-col gap-2" disabled={disabled}>
      <legend className="text-caption text-faint mb-2 font-semibold">How</legend>
      <div className="flex flex-wrap gap-2">
        {MODE_CHOICES.map((mode) => (
          <ChoiceChip
            disabled={disabled}
            isSelected={value === mode.id}
            key={mode.id}
            onSelect={() => onChange(mode.id)}
          >
            {mode.label}
          </ChoiceChip>
        ))}
      </div>
    </fieldset>
  );
}
