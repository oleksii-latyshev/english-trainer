import { RegistryContext, useAtom, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Mic, Shuffle } from 'lucide-react';
import { useContext, useState } from 'react';
import type { RetellPrompt } from '@/core/ipc';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Input } from '@/shared/ui/input';
import { promptSourceLabel } from '../../helpers/prompt-source';
import { RULES_LINE } from '../../helpers/round-plan';
import { promptAtom, promptOffsetAtom } from '../../model/atoms';
import { runDrillAtom } from '../../model/drill';

const FALLBACK: RetellPrompt = {
  text: 'Tell me about something you did recently.',
  source: { kind: 'fixed' },
};

type Props = { blockedReason: string | null };

export function RetellStart({ blockedReason }: Props) {
  const registry = useContext(RegistryContext);
  const [offset, setOffset] = useAtom(promptOffsetAtom);
  const suggested = Option.getOrElse(AsyncResult.value(useAtomValue(promptAtom)), () => FALLBACK);
  const [own, setOwn] = useState('');
  const writtenOwn = own.trim() !== '';
  const prompt = writtenOwn ? own.trim() : suggested.text;

  return (
    <GlassPanel
      aria-label="Your story"
      className="flex flex-col items-center gap-5 px-8 py-8 text-center"
    >
      <p className="text-muted m-0 max-w-xl">{RULES_LINE}</p>
      <div className="flex max-w-xl flex-col gap-1">
        <p className="m-0 text-2xl font-semibold">{prompt}</p>
        {!writtenOwn && (
          <p className="text-faint m-0 text-xs">{promptSourceLabel(suggested.source)}</p>
        )}
      </div>
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Button onClick={() => setOffset(offset + 1)} tone="secondary">
          <Shuffle aria-hidden="true" />
          Another prompt
        </Button>
        <Input
          aria-label="Or write your own prompt"
          onChange={(event) => setOwn(event.target.value)}
          placeholder="Or write your own prompt"
          value={own}
        />
      </div>
      <Button
        disabled={blockedReason !== null}
        onClick={() => registry.set(runDrillAtom, prompt)}
        tone="primary"
      >
        <Mic aria-hidden="true" />
        Begin round 1
      </Button>
      {blockedReason && <p className="text-faint m-0 text-xs">{blockedReason}</p>}
    </GlassPanel>
  );
}
