import { GlassPanel } from '@/shared/ui/glass-panel';
import { phrasesUsedLine } from '../../helpers/lesson-copy';
import type { LessonView } from '../../types';

type Props = {
  phrases: LessonView['phrases'];
};

export function PhrasesUsed({ phrases }: Props) {
  if (phrases.length === 0) return null;
  return (
    <section aria-label="Phrases of the day" className="flex flex-col gap-2">
      <h3 className="m-0 text-base font-semibold">{phrasesUsedLine(phrases)}</h3>
      <GlassPanel className="py-1">
        <ul className="m-0 flex list-none flex-col p-0">
          {phrases.map((phrase) => (
            <li
              className="border-line-soft flex flex-col gap-0.5 border-b px-4 py-2.5 last:border-b-0"
              data-used={phrase.in_conversation !== null}
              key={phrase.phrase}
            >
              <span className="font-semibold">{phrase.phrase}</span>
              {phrase.in_conversation === null ? (
                <span className="text-caption text-muted">Not used this time</span>
              ) : (
                <q className="text-caption text-muted" data-word-lookup>
                  {phrase.in_conversation}
                </q>
              )}
            </li>
          ))}
        </ul>
      </GlassPanel>
    </section>
  );
}
