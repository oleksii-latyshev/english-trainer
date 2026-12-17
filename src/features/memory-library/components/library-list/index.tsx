import { useAtom, useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { Bookmark, TriangleAlert } from 'lucide-react';
import { memoryTranslationsAtom, openedLearningMemoryAtom } from '@/core/learning-memory';
import { Button } from '@/shared/ui/button';
import { FilterChips } from '@/shared/ui/filter-chips';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Notice } from '@/shared/ui/notice';
import { SegmentedControl } from '@/shared/ui/segmented-control';
import { Switch } from '@/shared/ui/switch';
import { dueFirst, FILTERS, groupByDay, lessonLabel, ORDERS } from '../../helpers/dictionary';
import { emptyCopy } from '../../helpers/list-copy';
import { entryKey } from '../../helpers/memory-entries';
import {
  filterAtom,
  libraryAtom,
  openEntryKeyAtom,
  orderAtom,
  searchQueryAtom,
  showArchivedAtom,
  shownEntriesAtom,
} from '../../model/atoms';
import type { MemoryEntry, SayNow } from '../../types';
import { MemoryRow } from '../memory-row';

function EmptyList() {
  const query = useAtomValue(searchQueryAtom);
  const filter = useAtomValue(filterAtom);
  const copy = emptyCopy(query, filter);
  return (
    <GlassPanel>
      <div className="text-caption text-faint flex flex-col items-center gap-1 px-5 py-10 text-center">
        <Bookmark aria-hidden="true" size={24} />
        <div className="text-body text-foreground font-semibold">{copy.title}</div>
        <div>{copy.hint}</div>
      </div>
    </GlassPanel>
  );
}

type RowsProps = {
  label: string;
  entries: readonly MemoryEntry[];
  now: number;
  sayNow: SayNow;
};

function Rows({ label, entries, now, sayNow }: RowsProps) {
  const [openKey, setOpenKey] = useAtom(openEntryKeyAtom);
  return (
    <GlassPanel className="overflow-hidden">
      <ul aria-label={label} className="m-0 flex list-none flex-col p-0">
        {entries.map((entry) => {
          const key = entryKey(entry);
          return (
            <MemoryRow
              entry={entry}
              isOpen={openKey === key}
              key={key}
              now={now}
              onToggle={() => setOpenKey(openKey === key ? null : key)}
              sayNow={sayNow}
            />
          );
        })}
      </ul>
    </GlassPanel>
  );
}

function PhraseList({ sayNow }: { sayNow: SayNow }) {
  const entries = useAtomValue(shownEntriesAtom);
  const order = useAtomValue(orderAtom);
  const now = Date.now();

  if (entries.length === 0) return <EmptyList />;
  if (order === 'due') {
    return (
      <Rows entries={dueFirst(entries)} label="Phrases by next review" now={now} sayNow={sayNow} />
    );
  }
  return (
    <div className="flex flex-col gap-4">
      {groupByDay(entries, now).map((group) => {
        const lesson = lessonLabel(group.lessonPhrases);
        return (
          <section aria-label={group.title} className="flex flex-col gap-2" key={group.key}>
            <h3 className="text-caption text-quiet-foreground m-0 font-semibold">
              {group.title}
              {lesson && <span className="text-faint font-normal"> · {lesson}</span>}
            </h3>
            <Rows entries={group.entries} label={group.title} now={now} sayNow={sayNow} />
          </section>
        );
      })}
    </div>
  );
}

export function LibraryList({ sayNow }: { sayNow: SayNow }) {
  useAtomMount(memoryTranslationsAtom);
  const library = useAtomValue(libraryAtom);
  const retry = useAtomRefresh(openedLearningMemoryAtom);
  const [showArchived, setShowArchived] = useAtom(showArchivedAtom);
  const [filter, setFilter] = useAtom(filterAtom);
  const [order, setOrder] = useAtom(orderAtom);

  if (library.tag === 'loading') {
    return (
      <Notice role="status" tone="quiet">
        Loading Memory…
      </Notice>
    );
  }
  if (library.tag === 'unavailable') {
    return (
      <Notice className="rounded-control flex items-center gap-3 border" role="alert" tone="quiet">
        <TriangleAlert aria-hidden="true" size={18} />
        <span className="flex-1">Could not load Memory from local storage.</span>
        <Button onClick={retry} size="sm" tone="secondary">
          Try again
        </Button>
      </Notice>
    );
  }

  return (
    <section aria-label="Phrases in Memory" className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="sr-only">Phrases</h2>
        <FilterChips label="Show" onChange={setFilter} options={FILTERS} value={filter} />
        <div className="ml-auto flex items-center gap-4">
          <Switch checked={showArchived} label="Show archived" onCheckedChange={setShowArchived} />
          <SegmentedControl label="Sort" onChange={setOrder} options={ORDERS} value={order} />
        </div>
      </div>
      <PhraseList sayNow={sayNow} />
    </section>
  );
}
