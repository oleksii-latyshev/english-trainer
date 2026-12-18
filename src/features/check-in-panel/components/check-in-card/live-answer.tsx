import { MarkedTarget } from '@/shared/ui/marked-target';
import { splitTarget } from '../../helpers/target-split';

const NEWEST_WORDS = 3;

type Props = { text: string; target?: string };

export function LiveAnswer({ text, target = '' }: Props) {
  const words = text.split(/\s+/).filter((word) => word !== '');
  const settled = words.slice(0, Math.max(0, words.length - NEWEST_WORDS)).join(' ');
  const newest = words.slice(-NEWEST_WORDS).join(' ');
  const split = splitTarget(settled, target);
  return (
    <p
      aria-label="Live transcript"
      aria-live="off"
      role="status"
      className="text-cue leading-copy m-0 line-clamp-3 font-semibold wrap-anywhere"
    >
      {words.length === 0 ? (
        <span className="text-faint">Listening…</span>
      ) : (
        <>
          <MarkedTarget {...split} />
          {settled !== '' && newest !== '' && ' '}
          <span className="text-faint">{newest}</span>
        </>
      )}
      <span
        aria-hidden="true"
        className="bg-accent ml-0.5 inline-block h-4 w-0.5 translate-y-0.75 animate-pulse motion-reduce:animate-none"
      />
    </p>
  );
}
