import type { WordAnswer } from '../../types';

export function WordCaption({ answer }: { answer: WordAnswer }) {
  return (
    <article
      aria-label="Eva says"
      className="border-line bg-surface-2 text-eva-text backdrop-blur-glass leading-copy max-w-140 self-start rounded-2xl rounded-tl-md border px-4.5 py-3 text-lg"
    >
      <p className="m-0">
        «{answer.word}» — <strong className="text-ok-text font-bold">{answer.english}</strong>. Try
        it in a sentence.
      </p>
    </article>
  );
}
