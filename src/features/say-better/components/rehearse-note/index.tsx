import { Check } from 'lucide-react';
import type { RehearsalResult } from '@/core/say-better';
import { verdict } from '../../helpers/rehearse-copy';

type Props = { result: RehearsalResult };

export function RehearseNote({ result }: Props) {
  const { comparison } = result;
  const checks = [...comparison.words_to_take, ...comparison.corrections];
  return (
    <div
      className={`rounded-control flex w-full flex-col gap-2 border px-5 py-4 text-left ${result.passed ? 'border-ok-line bg-ok-bg' : 'border-warn-line bg-warn-soft'}`}
      role="status"
    >
      <b className={result.passed ? 'text-ok' : 'text-warn-text'}>{verdict(result.passed)}</b>
      <ul aria-label="Marked words" className="m-0 flex list-none flex-wrap gap-2 p-0">
        {checks.map((check) => (
          <li
            className={`text-caption inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 ${check.said ? 'border-ok-line bg-ok-soft text-ok-text' : 'border-quiet-line bg-quiet text-quiet-foreground'}`}
            key={check.phrase}
          >
            {check.said ? (
              <Check aria-hidden="true" className="size-3.5" />
            ) : (
              <span aria-hidden="true">·</span>
            )}
            {check.phrase}
            <span className="sr-only">{check.said ? ' said' : ' not said yet'}</span>
          </li>
        ))}
      </ul>
      <span className="text-muted" data-word-lookup>
        You said: “{comparison.retry_transcript}”
      </span>
    </div>
  );
}
