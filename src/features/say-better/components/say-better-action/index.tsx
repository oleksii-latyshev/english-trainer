import { useAtomValue } from '@effect/atom-react';
import { dueSayBetterCountAtom } from '@/core/say-better';
import { Button } from '@/shared/ui/button';
import { actionLabel } from '../../helpers/run-copy';

type Props = { onStart: () => void };

export function SayBetterAction({ onStart }: Props) {
  const dueCount = useAtomValue(dueSayBetterCountAtom);
  return (
    <Button disabled={dueCount === 0} onClick={onStart} tone="primary">
      {actionLabel(dueCount)}
    </Button>
  );
}
