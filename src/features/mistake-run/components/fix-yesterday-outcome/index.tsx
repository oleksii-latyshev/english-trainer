import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import type { SelfFixResult } from '@/core/mistakes';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { ContrastPair } from '@/shared/ui/contrast-pair';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { MarkedTyped } from '@/shared/ui/marked-typed';
import { stepGainLine } from '../../helpers/fix-yesterday-copy';

type Props = {
  result: SelfFixResult;
  said: string;
};

export function FixYesterdayOutcome({ result, said }: Props) {
  const registry = useContext(RegistryContext);
  const tone = result.passed ? 'border-ok-line bg-ok-bg' : 'border-line bg-surface';
  return (
    <div
      className={`${tone} rounded-control flex w-full max-w-xl flex-col gap-1.5 border px-5 py-4 text-left`}
      role="status"
    >
      <b>{result.note}</b>
      {result.typed && (
        <>
          <span className="text-muted">You wrote:</span>
          <MarkedTyped words={result.typed} />
          <span className="text-muted">Keep:</span>
        </>
      )}
      <MarkedRewrite rewrite={result.keep} transcript={said} />
      {result.explanation && (
        <p className="text-muted leading-copy m-0" data-word-lookup>
          {result.explanation}
        </p>
      )}
      <ContrastPair lines={result.contrast} />
      {result.passed && result.new_step !== null && (
        <span className="text-ok font-semibold">{stepGainLine(result.new_step)}</span>
      )}
      <div>
        <Button
          onClick={() => void createPlayback(registry).play(result.keep)}
          size="sm"
          tone="quiet"
        >
          <Volume2 aria-hidden="true" />
          Hear it
        </Button>
      </div>
    </div>
  );
}
