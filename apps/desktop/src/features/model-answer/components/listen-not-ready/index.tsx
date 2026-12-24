import { useAtomMount } from '@effect/atom-react';
import { Button } from '@/shared/ui/button';
import { EXAMPLE_NOT_READY, notReadyLine } from '../../helpers/answer-copy';
import { pollModelAnswerAtom } from '../../model/atoms';
import type { ModelAnswer } from '../../types';

type Props = { answer: ModelAnswer | null; isBusy: boolean; onNext: () => void };

function Polling() {
  useAtomMount(pollModelAnswerAtom);
  return null;
}

export function ListenNotReady({ answer, isBusy, onNext }: Props) {
  const isPolling = answer === null || answer.status === 'preparing' || answer.status === 'none';
  return (
    <section
      aria-label="Eva’s example is not ready"
      className="flex flex-col items-center gap-4 text-center"
    >
      {isPolling && <Polling />}
      <h2 className="m-0 text-2xl font-bold">{EXAMPLE_NOT_READY}</h2>
      <p className="text-muted leading-copy m-0 max-w-105">{notReadyLine(answer)}</p>
      <Button disabled={isBusy} onClick={onNext} tone="primary">
        Next: Talk
      </Button>
    </section>
  );
}
