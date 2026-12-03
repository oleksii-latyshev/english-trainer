type Word = {
  text: string;
  mark: 'kept' | 'wrong' | 'missing';
};

type Props = {
  words: readonly Word[];
};

export function MarkedTyped({ words }: Props) {
  return (
    <p className="text-body text-foreground leading-copy m-0" data-word-lookup>
      {words.map((word, index) => {
        const separator = index > 0 ? ' ' : '';
        if (word.mark === 'wrong') {
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: The words are positional output of one diff.
            <span key={index}>
              {separator}
              <s className="bg-danger-soft text-danger-text rounded-sm px-0.5">{word.text}</s>
            </span>
          );
        }
        if (word.mark === 'missing') {
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: The words are positional output of one diff.
            <span key={index}>
              {separator}
              <mark className="bg-ok-bg text-ok rounded-sm px-0.5">{word.text}</mark>
            </span>
          );
        }
        return (
          // biome-ignore lint/suspicious/noArrayIndexKey: The words are positional output of one diff.
          <span key={index}>
            {separator}
            {word.text}
          </span>
        );
      })}
    </p>
  );
}
