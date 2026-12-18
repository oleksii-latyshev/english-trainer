import { Button as BaseButton } from '@base-ui/react/button';
import type { ReactNode } from 'react';
import { choiceChip } from './styles';

export type ChipMark = 'none' | 'ok' | 'warn';

type Props = {
  isSelected: boolean;
  mark?: ChipMark;
  onSelect: () => void;
  disabled?: boolean;
  className?: string;
  children: ReactNode;
};

export function ChoiceChip({
  isSelected,
  mark = 'none',
  onSelect,
  disabled = false,
  className,
  children,
}: Props) {
  return (
    <BaseButton
      aria-pressed={isSelected}
      className={choiceChip({ mark, className })}
      disabled={disabled}
      onClick={onSelect}
      type="button"
    >
      {children}
    </BaseButton>
  );
}
