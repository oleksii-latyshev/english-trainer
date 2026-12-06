import { Button } from '@/shared/ui/button';
import { DrillEva } from '../drill-eva';

type Props = {
  kind: 'opening' | 'preparing' | 'failed' | 'empty' | 'unavailable';
  isRetrying: boolean;
  onRetry: () => void;
  onLeave: () => void;
};

const COPY = {
  opening: 'Opening Rehearse…',
  preparing: 'I am preparing your phrases. This takes a moment, and the page updates by itself.',
  failed: 'I could not prepare the phrases this time.',
  empty: 'Nothing to rehearse yet. Phrases from your next conversation will show up here.',
  unavailable: 'Could not open Rehearse.',
} as const;

export function DrillWaiting({ kind, isRetrying, onRetry, onLeave }: Props) {
  const canRetry = kind === 'failed' || kind === 'unavailable';
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-5" role="status">
      <DrillEva label="Eva" text={COPY[kind]} />
      <div className="flex flex-wrap justify-center gap-2">
        {canRetry && (
          <Button onClick={onRetry} pending={isRetrying} tone="primary">
            Try again
          </Button>
        )}
        {kind !== 'opening' && (
          <Button onClick={onLeave} tone="secondary">
            {kind === 'preparing' ? 'Finish later' : 'Back'}
          </Button>
        )}
      </div>
    </div>
  );
}
