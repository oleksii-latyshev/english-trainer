import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { checkedTitle, hiddenText, partLabel } from '../../helpers/run-copy';
import { hideAndSay, nextPart, peek, sayAgain } from '../../model/run';
import type { SayStep as SayStepState } from '../../types';
import { SayCapture } from '../say-capture';

type Props = {
  part: string;
  index: number;
  total: number;
  step: SayStepState;
  blockedReason: string | null;
};

function Result({ step }: { step: Extract<SayStepState, { tag: 'checked' }> }) {
  const { check, heard } = step;
  return (
    <div
      className={`flex flex-col gap-2.5 rounded-2xl border px-5 py-4 ${check.all_said ? 'border-ok-line bg-ok-bg' : 'border-warn-line bg-warn-bg'}`}
    >
      <b>{checkedTitle(check)}</b>
      <ul aria-label="Words of this part" className="m-0 flex list-none flex-wrap gap-1.5 p-0">
        {check.words.map((word, position) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: The words are positional output of one check.
          <li key={position}>
            <Chip tone={word.said ? 'success' : 'warning'}>
              <span aria-hidden="true">{word.said ? '✓' : '·'}</span> {word.text}
              <span className="sr-only">{word.said ? ' said' : ' missing'}</span>
            </Chip>
          </li>
        ))}
      </ul>
      <span className="text-caption text-muted">You said: “{heard}”</span>
    </div>
  );
}

export function SayStep({ part, index, total, step, blockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const isHidden = step.tag === 'hidden' && !step.isPeeking;
  const isLast = index + 1 >= total;
  return (
    <GlassPanel
      aria-label={partLabel(index, total)}
      className="flex w-full max-w-3xl flex-col gap-4 px-8 py-6"
    >
      <h2 className="text-faint m-0 text-xs font-semibold tracking-wider uppercase">
        {partLabel(index, total)}
      </h2>
      {isHidden ? (
        <p aria-hidden="true" className="text-muted leading-copy m-0 text-2xl tracking-widest">
          {hiddenText(part)}
        </p>
      ) : (
        <p className="text-ok-text leading-copy m-0 text-2xl" data-word-lookup>
          {part}
        </p>
      )}
      {step.tag === 'read' && (
        <div className="flex flex-wrap justify-end gap-2">
          <Button onClick={() => createPlayback(registry).play(part)} tone="secondary">
            <Volume2 aria-hidden="true" />
            Hear it
          </Button>
          <Button onClick={() => hideAndSay(registry)} tone="primary">
            Hide it and say it
          </Button>
        </div>
      )}
      {step.tag === 'hidden' && (
        <div className="flex flex-col items-center gap-2">
          <SayCapture blockedReason={blockedReason} target={{ index, part }} />
          <Button onClick={() => peek(registry)} size="sm" tone="quiet">
            {step.isPeeking ? 'Hide again' : 'Peek'}
          </Button>
        </div>
      )}
      {step.tag === 'checked' && (
        <>
          <Result step={step} />
          <div className="flex flex-wrap justify-end gap-2">
            <Button onClick={() => sayAgain(registry)} tone="secondary">
              Say it again
            </Button>
            <Button onClick={() => nextPart(registry)} tone="primary">
              {isLast ? 'Finish' : 'Next part'}
            </Button>
          </div>
        </>
      )}
    </GlassPanel>
  );
}
