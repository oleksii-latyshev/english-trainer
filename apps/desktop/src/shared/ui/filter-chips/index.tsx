import { ChoiceChip } from '@/shared/ui/choice-chip';
import { filterChips } from './styles';

type Option<T extends string> = { value: T; label: string };

type Props<T extends string> = {
  label: string;
  options: readonly Option<T>[];
  value: T;
  onChange: (value: T) => void;
  className?: string;
};

export function FilterChips<T extends string>({
  label,
  options,
  value,
  onChange,
  className,
}: Props<T>) {
  const { root, legend, chip } = filterChips();
  return (
    <fieldset className={root({ className })} data-slot="filter-chips">
      <legend className={legend()}>{label}</legend>
      {options.map((option) => (
        <ChoiceChip
          className={chip()}
          isSelected={option.value === value}
          key={option.value}
          onSelect={() => onChange(option.value)}
        >
          {option.label}
        </ChoiceChip>
      ))}
    </fieldset>
  );
}
