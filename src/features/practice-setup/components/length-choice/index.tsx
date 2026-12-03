import { ChoiceChip } from '@/shared/ui/choice-chip';
import { LENGTH_CHOICES } from '../../constants';
import type { DurationGoalSeconds } from '../../types';

type Props = {
  value: DurationGoalSeconds;
  onChange: (duration: DurationGoalSeconds) => void;
  disabled: boolean;
};

export function LengthChoice({ value, onChange, disabled }: Props) {
  return (
    <fieldset className="flex min-w-0 flex-col gap-2" disabled={disabled}>
      <legend className="text-caption text-faint mb-2 font-semibold">Length</legend>
      <div className="flex flex-wrap gap-2">
        {LENGTH_CHOICES.map((choice) => (
          <ChoiceChip
            disabled={disabled}
            isSelected={value === choice.value}
            key={choice.label}
            onSelect={() => onChange(choice.value)}
          >
            {choice.label}
          </ChoiceChip>
        ))}
      </div>
    </fieldset>
  );
}
