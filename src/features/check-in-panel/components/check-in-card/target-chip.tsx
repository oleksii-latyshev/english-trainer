import { Chip } from '@/shared/ui/chip';

type Props = { lead: string; target: string };

export function TargetChip({ lead, target }: Props) {
  return (
    <Chip size="target" tone="sky">
      {lead} <strong className="font-bold">{target}</strong>
    </Chip>
  );
}
