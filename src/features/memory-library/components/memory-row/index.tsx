import { ChevronDown } from 'lucide-react';
import { type MouseEvent, useId } from 'react';
import { isDueToday, nextReviewLabel, statusLabel } from '../../helpers/library-copy';
import { isSelectingInside } from '../../helpers/text-selection';
import type { MemoryEntry, SayNow } from '../../types';
import { EntryDetail } from '../entry-detail';
import { SourceChips } from '../source-chips';
import { StatusDot } from '../status-dot';
import { memoryRow } from './styles';

type Props = {
  entry: MemoryEntry;
  isOpen: boolean;
  now: number;
  onToggle: () => void;
  sayNow: SayNow;
};

export function MemoryRow({ entry, isOpen, now, onToggle, sayNow }: Props) {
  const detailId = useId();
  const item = entry.card;
  const isDue = isDueToday(item.next_review_at, item.status, now);
  const { item: itemClass, toggle, cell, chevron } = memoryRow({ isOpen });

  function handleToggle(event: MouseEvent<HTMLButtonElement>) {
    const isKeyboard = event.detail === 0;
    if (!isKeyboard && isSelectingInside(event.currentTarget)) {
      event.preventDefault();
      return;
    }
    onToggle();
  }

  return (
    <li className={itemClass()}>
      <button
        aria-controls={detailId}
        aria-expanded={isOpen}
        className={toggle()}
        onClick={handleToggle}
        type="button"
      >
        <span className="text-body min-w-0">
          <span className="font-semibold">{item.phrase}</span>
          {item.translation && (
            <span className="text-faint" lang={item.translation.native_language}>
              {' · '}
              {item.translation.translation}
            </span>
          )}
        </span>
        <span className={cell()}>
          <SourceChips card={item} />
        </span>
        <span
          className={cell({
            className: 'text-caption text-quiet-foreground flex items-center gap-1.5',
          })}
        >
          <StatusDot status={item.status} />
          {statusLabel(item.status)}
        </span>
        <span
          className={cell({
            className: isDue
              ? 'text-accent-text text-caption font-semibold'
              : 'text-caption text-quiet-foreground',
          })}
        >
          {nextReviewLabel(item.next_review_at, item.status, now)}
        </span>
        <span className="text-faint flex justify-center">
          <ChevronDown aria-hidden="true" className={chevron()} />
        </span>
      </button>
      <div hidden={!isOpen} id={detailId}>
        {isOpen && <EntryDetail entry={entry} now={now} sayNow={sayNow} />}
      </div>
    </li>
  );
}
