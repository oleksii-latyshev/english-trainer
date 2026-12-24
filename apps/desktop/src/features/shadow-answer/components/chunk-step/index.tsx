import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { HeardWords } from '@/shared/ui/heard-words';
import { Notice } from '@/shared/ui/notice';
import { ProgressBar } from '@/shared/ui/progress-bar';
import { hearChunk, SLOWER_RATE } from '../../model/playback';
import { chunkAgain, currentChunk, nextChunk } from '../../model/shadow';
import type { ShadowRun } from '../../types';
import { ChunkCapture } from '../chunk-capture';

type Props = { run: ShadowRun; onClose: () => void };

export function ChunkStep({ run, onClose }: Props) {
  const registry = useContext(RegistryContext);
  const chunk = currentChunk(run) ?? '';
  const take = run.takes[run.index] ?? null;
  const total = run.chunks.length;
  const isLast = run.index >= total - 1;

  function next() {
    hearChunk(registry, nextChunk(registry));
  }

  return (
    <>
      <div className="flex items-center gap-3">
        <span className="text-caption text-faint shrink-0" role="status">
          Chunk {run.index + 1} of {total}
        </span>
        <ProgressBar
          className="min-w-0 flex-1"
          label="Shadowing progress"
          max={total}
          value={run.index}
        />
        <Button onClick={onClose} size="sm" tone="quiet">
          Close
        </Button>
      </div>
      {take === null ? (
        <p className="text-body text-foreground leading-copy m-0 font-semibold wrap-anywhere">
          {chunk}
        </p>
      ) : (
        <div className="flex flex-col gap-1">
          <HeardWords className="text-body font-semibold" words={take.take.words} />
          <span className="text-caption text-ok font-semibold">
            {take.take.heard} of {take.take.total} words
          </span>
          <span className="text-caption text-muted">You said: “{take.heard}”</span>
        </div>
      )}
      <div className="flex flex-wrap gap-2">
        <Button onClick={() => hearChunk(registry, chunk)} size="sm" tone="secondary">
          <Volume2 aria-hidden="true" />
          Hear it
        </Button>
        <Button onClick={() => hearChunk(registry, chunk, SLOWER_RATE)} size="sm" tone="secondary">
          Slower
        </Button>
      </div>
      {run.checkFailed && (
        <Notice className="rounded-control border" role="alert" tone="warn">
          Could not check this chunk. Please try again.
        </Notice>
      )}
      {take === null ? (
        <ChunkCapture onSkip={next} />
      ) : (
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => chunkAgain(registry)} size="sm" tone="secondary">
            Again
          </Button>
          <Button onClick={next} size="sm" tone="primary">
            {isLast ? 'Finish' : 'Next chunk'}
          </Button>
        </div>
      )}
    </>
  );
}
