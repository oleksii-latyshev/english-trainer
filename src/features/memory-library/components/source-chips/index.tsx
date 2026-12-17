import type { MemoryPhraseCard } from '@/core/learning-memory';
import { Chip } from '@/shared/ui/chip';
import { sourceLabel, sourcesOf } from '../../helpers/dictionary';

export function SourceChips({ card }: { card: MemoryPhraseCard }) {
  return (
    <span className="flex flex-wrap gap-1">
      {sourcesOf(card).map((source) => (
        <Chip key={source} tone={source === 'phrase_of_the_day' ? 'sky' : 'warning'}>
          {sourceLabel(source)}
        </Chip>
      ))}
    </span>
  );
}
