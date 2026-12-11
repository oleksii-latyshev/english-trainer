import { HintPill } from '@/shared/ui/hint-pill';

type Props = { phrase: string | null };

export function PhraseHint({ phrase }: Props) {
  return (
    <div aria-live="polite">{phrase && <HintPill label="Good moment for" line={phrase} />}</div>
  );
}
