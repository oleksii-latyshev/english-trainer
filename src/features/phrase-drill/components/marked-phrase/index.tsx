import { highlight } from '../../helpers/phrase-copy';

type Props = { text: string; forms: readonly string[] };

export function MarkedPhrase({ text, forms }: Props) {
  return (
    <span className="leading-copy" data-word-lookup>
      {highlight(text, forms).map((part, index) =>
        part.isMatch ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: The runs are positional output of one sentence.
          <mark className="bg-ok-bg text-ok rounded-sm px-1" key={index}>
            {part.text}
          </mark>
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: The runs are positional output of one sentence.
          <span key={index}>{part.text}</span>
        ),
      )}
    </span>
  );
}
