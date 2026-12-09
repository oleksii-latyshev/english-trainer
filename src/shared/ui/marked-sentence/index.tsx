type Word = {
  text: string;
  flagged: boolean;
};

type Props = {
  words: readonly Word[];
  before?: string;
  after?: string;
};

const FLAGGED =
  'bg-warn-soft text-warn-text decoration-warn rounded-sm px-0.5 underline decoration-wavy underline-offset-4';

export function MarkedSentence({ words, before = '', after = '' }: Props) {
  return (
    <p className="text-body text-foreground leading-copy m-0 wrap-anywhere" data-word-lookup>
      {before && <span className="text-faint">{before} </span>}
      {words.map((word, index) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: The words are the positional output of one sentence.
        <span key={index}>
          {index > 0 && ' '}
          {word.flagged ? <mark className={FLAGGED}>{word.text}</mark> : word.text}
        </span>
      ))}
      {after && <span className="text-faint"> {after}</span>}
    </p>
  );
}
