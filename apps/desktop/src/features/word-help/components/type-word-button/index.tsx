import { Languages } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { useWordHelp } from '../../model/use-word-help';

type Props = {
  isDisabled: boolean;
};

export function TypeWordButton({ isDisabled }: Props) {
  const { state, open, close } = useWordHelp();
  const isOpen = state.tag !== 'closed';
  return (
    <Button
      aria-expanded={isOpen}
      className="aria-expanded:border-accent-line aria-expanded:bg-accent-soft"
      disabled={isDisabled && !isOpen}
      onClick={isOpen ? close : open}
      size="lg"
      tone="secondary"
    >
      <Languages aria-hidden="true" />
      Type a word
    </Button>
  );
}
