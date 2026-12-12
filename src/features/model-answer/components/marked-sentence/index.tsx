import { markPhrases } from '../../helpers/phrase-marks';

type Props = { text: string; wordings: readonly string[] };

export function MarkedSentence({ text, wordings }: Props) {
  return (
    <>
      {markPhrases(text, wordings).map((part) =>
        part.isPhrase ? (
          <mark className="bg-ok-soft text-ok-text rounded-md px-1" data-phrase key={part.offset}>
            {part.text}
          </mark>
        ) : (
          <span key={part.offset}>{part.text}</span>
        ),
      )}
    </>
  );
}
