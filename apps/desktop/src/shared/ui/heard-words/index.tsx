import { tv } from '../tv';
import { type HeardWord, keyedWords } from './keyed-words';

type Props = { words: readonly HeardWord[]; className?: string };

const heardWords = tv({ base: 'leading-copy m-0' });

export function HeardWords({ words, className }: Props) {
  return (
    <p className={heardWords({ className })}>
      {keyedWords(words).map((word) => (
        <span
          className={word.heard ? undefined : 'text-warn-text underline decoration-dotted'}
          data-heard={word.heard}
          key={word.key}
        >
          {word.text}{' '}
        </span>
      ))}
    </p>
  );
}
