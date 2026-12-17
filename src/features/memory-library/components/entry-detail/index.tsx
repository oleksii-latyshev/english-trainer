import { useAtomSet } from '@effect/atom-react';
import { Archive, Mic, Trash2 } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { whereMet } from '../../helpers/dictionary';
import { gapLabel, kindLabel, nextReviewLabel, statusLabel } from '../../helpers/library-copy';
import { entryLabel, entryRef, entryStatus, usedOnOwnCount } from '../../helpers/memory-entries';
import { archiveEntryAtom, pendingDeleteAtom } from '../../model/atoms';
import type { MemoryEntry, SayNow } from '../../types';
import { EvidenceList } from '../evidence-list';

type Props = { entry: MemoryEntry; now: number; sayNow: SayNow };

function Fact({ term, lang, children }: { term: string; lang?: string; children: string }) {
  return (
    <>
      <dt className="text-faint">{term}</dt>
      <dd className="m-0" lang={lang}>
        {children}
      </dd>
    </>
  );
}

export function EntryDetail({ entry, now, sayNow }: Props) {
  const archive = useAtomSet(archiveEntryAtom);
  const askDelete = useAtomSet(pendingDeleteAtom);
  const item = entry.card;
  const label = entryLabel(entry);
  const isArchived = entryStatus(entry) === 'archived';
  const meaning = item.meaning_or_note.trim();

  return (
    <div className="max-narrow:grid-cols-1 grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-start gap-6 px-5 pb-4">
      <dl className="text-caption m-0 grid grid-cols-[auto_1fr] gap-x-3.5 gap-y-1.5">
        {meaning && <Fact term="Meaning">{meaning}</Fact>}
        {item.translation && (
          <Fact lang={item.translation.native_language} term="Translation">
            {item.translation.translation}
          </Fact>
        )}
        <Fact term="Kind">{kindLabel(entry)}</Fact>
        <Fact term="Status">{statusLabel(item.status)}</Fact>
        <Fact term="Next review">{nextReviewLabel(item.next_review_at, item.status, now)}</Fact>
        <Fact term="Gap between reviews">{gapLabel(item.interval_days)}</Fact>
        <Fact term="Used on your own">{String(usedOnOwnCount(entry))}</Fact>
      </dl>
      <div className="flex flex-col gap-3">
        <section aria-label="Where you met it" className="text-caption flex flex-col gap-1">
          <span className="text-faint text-xs font-semibold">Where you met it</span>
          {whereMet(item, now).map((place) => (
            <span key={place}>{place}</span>
          ))}
        </section>
        <EvidenceList entryRef={entryRef(entry)} />
        <div className="flex items-center gap-2">
          {!isArchived && (
            <Button
              disabled={sayNow.isDisabled}
              onClick={() => sayNow.onSay(entryRef(entry))}
              size="sm"
              tone="primary"
            >
              <Mic aria-hidden="true" />
              Say it now
            </Button>
          )}
          {!isArchived && (
            <Button
              aria-label={`Archive ${label}`}
              iconOnly
              onClick={() => archive(entry)}
              size="sm"
              tone="secondary"
            >
              <Archive aria-hidden="true" />
            </Button>
          )}
          <Button
            aria-label={`Delete ${label}`}
            iconOnly
            onClick={() => askDelete(entry)}
            size="sm"
            tone="secondary"
          >
            <Trash2 aria-hidden="true" />
          </Button>
        </div>
      </div>
    </div>
  );
}
