import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { INTERVIEW_KINDS } from '../../constants';
import type { InterviewKind } from '../../types';

type Props = {
  isDisabled: boolean;
  onStart: (kind: InterviewKind) => void;
};

export function MockInterviewCard({ isDisabled, onStart }: Props) {
  return (
    <GlassPanel aria-label="Mock interview" className="flex flex-col gap-3 p-5">
      <h2 className="text-caption text-faint font-semibold">Mock interview</h2>
      <p className="text-control text-muted m-0">
        Six questions from a real interviewer. Eva asks one follow-up when an answer is short, and
        you see how it went when it ends.
      </p>
      <div className="flex flex-wrap gap-2">
        {INTERVIEW_KINDS.map((kind) => (
          <Button
            className="flex-1"
            disabled={isDisabled}
            key={kind.id}
            onClick={() => onStart(kind.id)}
            tone="secondary"
          >
            {kind.label}
          </Button>
        ))}
      </div>
    </GlassPanel>
  );
}
