import { Timer } from 'lucide-react';
import { PracticeTile } from '@/shared/ui/practice-tile';

type Props = { onOpen: () => void };

export function RetellCard({ onOpen }: Props) {
  return (
    <PracticeTile
      description="A fluency drill: tell one story in 4, 3 and 2 minutes."
      icon={<Timer size={18} strokeWidth={1.8} />}
      onOpen={onOpen}
      title="Retell 4/3/2"
    />
  );
}
