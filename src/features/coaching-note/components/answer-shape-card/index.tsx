import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Chip } from '@/shared/ui/chip';
import { chipLabel, partLabel } from '../../helpers/shape-copy';
import { answerShapeAtom } from '../../model/atoms';
import type { AnswerShape } from '../../types';

const STATUS_TONE = { present: 'success', weak: 'warning', missing: 'neutral' } as const;

function YouSaid({ shape }: { shape: AnswerShape }) {
  return (
    <div className="bg-quiet flex flex-col gap-1.5 rounded-xl px-3 py-2.5">
      <h5 className="text-caption text-faint m-0 font-normal">You said</h5>
      <p className="text-caption text-faint leading-copy m-0">{shape.question}</p>
      <p className="text-body text-foreground leading-copy m-0" data-word-lookup>
        {shape.answer}
      </p>
    </div>
  );
}

function Reshaped({ shape }: { shape: AnswerShape }) {
  return (
    <div className="flex flex-col gap-1.5">
      <h5 className="text-caption text-faint m-0 font-normal">The same answer, reshaped</h5>
      <ul className="m-0 flex list-none flex-col gap-1.5 p-0">
        {shape.reshaped.map((line) => (
          <li className="flex items-baseline gap-2" key={line.part}>
            <span className="text-caption text-faint w-16 shrink-0 font-semibold">
              {partLabel(line.part)}
            </span>
            <span className="text-body text-foreground leading-copy" data-word-lookup>
              {line.text}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function Card({ shape }: { shape: AnswerShape }) {
  return (
    <section
      aria-label="Shape of one answer"
      className="border-line flex flex-col gap-2.5 rounded-xl border px-3.5 py-3"
    >
      <h4 className="text-caption text-faint m-0 font-normal">Shape of one answer</h4>
      <div className="flex flex-wrap items-center gap-1.5">
        {shape.ratings.map((rating) => (
          <Chip key={rating.part} tone={STATUS_TONE[rating.status]}>
            {chipLabel(rating.part, rating.status)}
          </Chip>
        ))}
      </div>
      <p className="text-caption text-muted leading-copy m-0">{shape.summary}</p>
      <YouSaid shape={shape} />
      <Reshaped shape={shape} />
    </section>
  );
}

export function AnswerShapeCardBlock({ sessionId }: { sessionId: number }) {
  const shape = Option.getOrNull(AsyncResult.value(useAtomValue(answerShapeAtom(sessionId))));
  return shape ? <Card shape={shape} /> : null;
}
