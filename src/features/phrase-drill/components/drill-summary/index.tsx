import type { PhraseDrillItem } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { resultLabel, summaryTitle } from '../../helpers/drill-copy';

type Props = { items: readonly PhraseDrillItem[]; onLeave: () => void };

export function DrillSummary({ items, onLeave }: Props) {
  return (
    <section
      aria-label="Rehearse summary"
      className="mx-auto flex w-full max-w-205 flex-1 flex-col justify-center gap-4"
    >
      <span className="text-caption text-muted font-semibold">Rehearse · done</span>
      <h2 className="m-0 text-3xl font-bold">{summaryTitle(items.length)}</h2>
      <p className="text-muted m-0">Try one of them in your next conversation.</p>
      <ul className="m-0 flex list-none flex-col gap-3 p-0">
        {items.map((item) => (
          <li key={item.key}>
            <GlassPanel className="flex items-center gap-4 rounded-2xl px-5 py-4">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-ok text-lg font-bold">{item.phrase}</span>
                <span className="text-muted" data-word-lookup>
                  {item.meaning}
                </span>
              </div>
              <Chip size="md" tone={item.first_try === true ? 'success' : 'warning'}>
                {resultLabel(item.first_try)}
              </Chip>
            </GlassPanel>
          </li>
        ))}
      </ul>
      <div>
        <Button onClick={onLeave} tone="primary">
          Done
        </Button>
      </div>
    </section>
  );
}
