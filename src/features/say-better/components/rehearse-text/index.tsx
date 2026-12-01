import { firstLetterHint, type RehearsePass, rehearseTokens } from '../../helpers/rehearse-blanks';

type Props = {
  said: string;
  better: string;
  pass: RehearsePass;
  isPeeking: boolean;
};

export function RehearseText({ said, better, pass, isPeeking }: Props) {
  const tokens = rehearseTokens(said, better, pass);
  return (
    <p className="text-foreground m-0 text-center text-2xl leading-relaxed" data-word-lookup>
      {tokens.map((token, index) => {
        if (token.isBlank) {
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: The tokens are positional output of one text.
            <span className="inline-block" key={index}>
              <span className="sr-only">blank</span>
              {isPeeking ? (
                <span aria-hidden="true" className="text-accent border-accent border-b-2">
                  {firstLetterHint(token.text)}
                  {' '.repeat(Math.max(1, token.text.length - 2))}
                </span>
              ) : (
                <span aria-hidden="true" className="border-accent border-b-2">
                  {' '.repeat(Math.max(2, token.text.length))}
                </span>
              )}
            </span>
          );
        }
        if (token.isChanged) {
          return (
            // biome-ignore lint/suspicious/noArrayIndexKey: The tokens are positional output of one text.
            <mark className="bg-ok-bg text-ok rounded-sm px-0.5" key={index}>
              {token.text}
            </mark>
          );
        }
        // biome-ignore lint/suspicious/noArrayIndexKey: The tokens are positional output of one text.
        return <span key={index}>{token.text}</span>;
      })}
    </p>
  );
}
