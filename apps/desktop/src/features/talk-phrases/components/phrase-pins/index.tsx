import { Check } from 'lucide-react';
import type { TalkPhrase } from '@/core/practice-session';
import { Chip } from '@/shared/ui/chip';
import { type PinTone, pinsLabel, pinTone, usedCount } from '../../helpers/pin-copy';

type Props = { phrases: readonly TalkPhrase[]; hint: string | null };

const CHIP_TONE = { used: 'success', hinted: 'sky', waiting: 'neutral' } as const satisfies Record<
  PinTone,
  'success' | 'sky' | 'neutral'
>;

export function PhrasePins({ phrases, hint }: Props) {
  if (phrases.length === 0) return null;
  return (
    <section aria-label={pinsLabel(phrases)} className="mb-3 flex flex-wrap items-center gap-2">
      <span className="text-caption text-muted font-semibold">
        Phrases {usedCount(phrases)} / {phrases.length}
      </span>
      {phrases.map((phrase) => {
        const tone = pinTone(phrase, hint);
        return (
          <Chip key={phrase.phrase} size="md" tone={CHIP_TONE[tone]}>
            {tone === 'used' && <Check aria-hidden="true" className="size-3.5" />}
            {phrase.phrase}
            {tone === 'used' && <span className="sr-only">, used</span>}
          </Chip>
        );
      })}
    </section>
  );
}
