import { Users } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { PracticeTile } from '@/shared/ui/practice-tile';
import { ROLE_PLAY_KINDS } from '../../constants';
import type { RolePlayKind } from '../../types';

type Props = {
  isDisabled: boolean;
  onStart: (kind: RolePlayKind) => void;
};

export function RolePlayCard({ isDisabled, onStart }: Props) {
  return (
    <PracticeTile
      description="Eva plays a colleague. Reach the goal in four turns."
      icon={<Users size={18} strokeWidth={1.8} />}
      title="Work role-plays"
    >
      {ROLE_PLAY_KINDS.map((kind) => (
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
