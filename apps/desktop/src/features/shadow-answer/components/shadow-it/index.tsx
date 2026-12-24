import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { AudioLines } from 'lucide-react';
import { useContext, useEffect } from 'react';
import { Button } from '@/shared/ui/button';
import { isFinished } from '../../helpers/shadow-copy';
import { hearChunk, stopHearing } from '../../model/playback';
import {
  closeShadowing,
  releaseShadowing,
  shadowEffectsAtom,
  shadowRunAtom,
  startShadowing,
} from '../../model/shadow';
import { ChunkStep } from '../chunk-step';
import { ShadowSummary } from '../shadow-summary';

type Props = { text: string };

export function ShadowIt({ text }: Props) {
  useAtomMount(shadowEffectsAtom);
  const registry = useContext(RegistryContext);
  const run = useAtomValue(shadowRunAtom);
  useEffect(() => () => releaseShadowing(registry, text), [registry, text]);

  function close() {
    stopHearing(registry);
    closeShadowing(registry);
  }

  if (run === null || run.text !== text) {
    return (
      <Button
        disabled={text.trim() === ''}
        onClick={() => hearChunk(registry, startShadowing(registry, text))}
        size="sm"
        tone="quiet"
      >
        <AudioLines aria-hidden="true" />
        Shadow it
      </Button>
    );
  }
  return (
    <section
      aria-label="Shadow the better version"
      className="border-line flex basis-full flex-col gap-2.5 rounded-xl border border-dashed px-3.5 py-3"
    >
      {isFinished(run) ? (
        <ShadowSummary onClose={close} run={run} />
      ) : (
        <ChunkStep onClose={close} run={run} />
      )}
    </section>
  );
}
