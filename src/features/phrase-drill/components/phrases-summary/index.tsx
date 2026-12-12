import type { PhraseCard } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import {
  materialSourceLabel,
  readyLabel,
  SUMMARY_NOTE,
  summaryTitle,
} from '../../helpers/phrase-copy';

type Props = { entries: readonly PhraseCard[]; nextLabel: string; onNext: () => void };

export function PhrasesSummary({ entries, nextLabel, onNext }: Props) {
  return (
    <section
      aria-label="Phrases summary"
      className="mx-auto flex w-full max-w-205 flex-1 flex-col justify-center gap-4"
    >
      <span className="text-caption text-muted font-semibold">Phrases of the day · done</span>
      <h2 className="m-0 text-3xl font-bold">{summaryTitle(entries.length)}</h2>
      <ul className="m-0 flex list-none flex-col gap-3 p-0">
        {entries.map((entry) => (
          <li key={entry.position}>
            <GlassPanel className="flex items-center gap-4 rounded-2xl px-5 py-4">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-ok text-lg font-bold">{entry.material.phrase}</span>
                <span className="text-muted" data-word-lookup>
                  {materialSourceLabel(entry.material)} · {entry.material.meaning}
                </span>
              </div>
              <Chip size="md" tone={entry.use_result.used ? 'success' : 'warning'}>
                {readyLabel(entry)}
              </Chip>
            </GlassPanel>
          </li>
        ))}
      </ul>
      <p className="text-muted m-0">{SUMMARY_NOTE}</p>
      <div>
        <Button onClick={onNext} tone="primary">
          {nextLabel}
        </Button>
      </div>
    </section>
  );
}
