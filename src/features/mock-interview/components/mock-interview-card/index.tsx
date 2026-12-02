import { Briefcase } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { PracticeTile } from '@/shared/ui/practice-tile';
import { INTERVIEW_KINDS } from '../../constants';
import type { InterviewKind } from '../../types';

type Props = {
  isDisabled: boolean;
  onStart: (kind: InterviewKind) => void;
};

export function MockInterviewCard({ isDisabled, onStart }: Props) {
  return (
    <PracticeTile
      description="Six interview questions with a follow-up. Pick a kind to start."
      icon={<Briefcase size={18} strokeWidth={1.8} />}
      title="Mock interview"
    >
      {INTERVIEW_KINDS.map((kind) => (
        <Button
          disabled={isDisabled}
          key={kind.id}
          onClick={() => onStart(kind.id)}
          size="sm"
          tone="secondary"
        >
          {kind.label}
        </Button>
      ))}
    </PracticeTile>
  );
}
