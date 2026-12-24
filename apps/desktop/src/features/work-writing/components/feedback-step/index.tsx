import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { ContrastPair } from '@/shared/ui/contrast-pair';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { MarkedTyped } from '@/shared/ui/marked-typed';
import { DIMENSION_NAMES } from '../../helpers/run-copy';
import type { WorkFeedbackView } from '../../types';

type Props = {
  feedback: WorkFeedbackView;
  onSay: () => void;
  onAnother: () => void;
};

export function FeedbackStep({ feedback, onSay, onAnother }: Props) {
  const registry = useContext(RegistryContext);
  return (
    <GlassPanel
      aria-label="Feedback on your message"
      className="flex w-full max-w-3xl flex-col gap-4 px-8 py-6"
    >
      <ul className="m-0 grid list-none grid-cols-[repeat(auto-fit,minmax(12rem,1fr))] gap-2.5 p-0">
        {feedback.dimensions.map((entry) => (
          <li
            className={`flex flex-col gap-1 rounded-2xl border px-3 py-2.5 ${entry.ok ? 'border-ok-line bg-ok-bg' : 'border-warn-line bg-warn-bg'}`}
            key={entry.dimension}
          >
            <span className="flex items-center gap-2">
              <b className="text-caption">{DIMENSION_NAMES[entry.dimension]}</b>
              <Chip className="ml-auto" tone={entry.ok ? 'success' : 'warning'}>
                {entry.ok ? 'Good' : 'Fix'}
              </Chip>
            </span>
            <span className="text-caption text-muted leading-copy">{entry.note}</span>
          </li>
        ))}
      </ul>
      <h2 className="text-caption text-muted m-0 font-semibold">Your message, corrected</h2>
      <MarkedTyped words={feedback.diff} />
      {feedback.fixes.length > 0 && (
        <>
          <h2 className="text-caption text-muted m-0 font-semibold">Why</h2>
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {feedback.fixes.map((fix) => (
              <li
                className="border-line bg-quiet flex flex-col gap-1 rounded-2xl border px-3.5 py-2.5"
                key={`${fix.original}:${fix.better}`}
              >
                <ContrastPair
                  lines={[
                    { label: 'Better', sentence: fix.better },
                    { label: 'You', sentence: fix.original },
                  ]}
                />
                <p className="text-body leading-copy m-0">{fix.why}</p>
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="flex flex-wrap items-center gap-2">
        <Button onClick={() => createPlayback(registry).play(feedback.improved)} tone="secondary">
          <Volume2 aria-hidden="true" />
          Hear it
        </Button>
        <Button onClick={onAnother} tone="quiet">
          Write another
        </Button>
        <Button className="ml-auto" onClick={onSay} tone="primary">
          Say it
        </Button>
      </div>
    </GlassPanel>
  );
}
