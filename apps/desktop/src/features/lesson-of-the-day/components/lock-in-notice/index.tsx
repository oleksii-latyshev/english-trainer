import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';

type Props = { kind: 'waiting' } | { kind: 'empty'; onNext: () => void };

export function LockInNotice(props: Props) {
  if (props.kind === 'waiting') {
    return (
      <Notice role="status" tone="quiet">
        Eva is still reviewing your answers. Lock it in opens when the Debrief is ready.
      </Notice>
    );
  }
  return (
    <Notice className="flex items-center gap-3" role="status" tone="quiet">
      <span className="flex-1">Nothing to lock in from this conversation.</span>
      <Button onClick={props.onNext} size="sm" tone="secondary">
        Next
      </Button>
    </Notice>
  );
}
