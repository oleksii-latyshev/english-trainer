import { PenLine } from 'lucide-react';
import { PracticeTile } from '@/shared/ui/practice-tile';

type Props = { onOpen: () => void };

export function WorkWritingCard({ onOpen }: Props) {
  return (
    <PracticeTile
      description="Write a Slack reply, a PR comment or an update, then say it aloud."
      icon={<PenLine size={18} strokeWidth={1.8} />}
      onOpen={onOpen}
      title="Write for work"
    />
  );
}
