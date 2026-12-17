import { RegistryContext } from '@effect/atom-react';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { HeardWords } from '@/shared/ui/heard-words';
import { shadowSummary, summaryLine } from '../../helpers/shadow-copy';
import { hearChunk } from '../../model/playback';
import { startShadowing } from '../../model/shadow';
import type { ShadowRun } from '../../types';

type Props = { run: ShadowRun; onClose: () => void };

export function ShadowSummary({ run, onClose }: Props) {
  const registry = useContext(RegistryContext);
  return (
    <>
      <p className="text-body text-foreground m-0 font-semibold" role="status">
        {summaryLine(shadowSummary(run), run.chunks.length)}
      </p>
      <ul className="m-0 flex list-none flex-col gap-1 p-0">
        {run.chunks.map((chunk, index) => {
          const take = run.takes[index] ?? null;
          return (
            <li className="text-caption" key={chunk}>
              {take === null ? (
                <span className="text-faint">{chunk} · skipped</span>
              ) : (
                <HeardWords words={take.take.words} />
              )}
            </li>
          );
        })}
      </ul>
      <div className="flex flex-wrap gap-2">
        <Button
          onClick={() => hearChunk(registry, startShadowing(registry, run.text))}
          size="sm"
          tone="secondary"
        >
          Shadow again
        </Button>
        <Button onClick={onClose} size="sm" tone="quiet">
          Close
        </Button>
      </div>
    </>
  );
}
