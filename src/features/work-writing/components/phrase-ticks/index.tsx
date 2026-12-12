import { Check } from 'lucide-react';
import { Chip } from '@/shared/ui/chip';
import { isPhraseWritten } from '../../helpers/phrase-ticks';
import type { DayPhrase } from '../../types';

type Props = { phrases: readonly DayPhrase[]; draft: string };

export function PhraseTicks({ phrases, draft }: Props) {
  if (phrases.length === 0) return null;
  return (
    <section aria-label="Phrases of the day" className="flex flex-wrap items-center gap-1.5">
      <span className="text-caption text-muted mr-1 font-semibold">Phrases of the day</span>
      <ul className="m-0 flex list-none flex-wrap gap-1.5 p-0">
        {phrases.map((phrase) => {
          const isWritten = isPhraseWritten(draft, phrase);
          return (
            <li data-written={isWritten} key={phrase.phrase}>
              <Chip tone={isWritten ? 'success' : 'neutral'}>
                {isWritten && <Check aria-hidden="true" className="mr-1 inline size-3" />}
                {phrase.phrase}
                <span className="sr-only">{isWritten ? ' written' : ' not written yet'}</span>
              </Chip>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
