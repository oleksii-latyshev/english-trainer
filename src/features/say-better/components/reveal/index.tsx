import type { SayBetterResult } from '@/core/say-better';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { PhraseChecks } from '@/shared/ui/phrase-checks';
import { resultNote } from '../../helpers/run-copy';

type Props = { result: SayBetterResult };

export function Reveal({ result }: Props) {
  const { comparison } = result;
  return (
    <div className="flex w-full max-w-2xl flex-col gap-4 text-left">
      <p className={`m-0 text-center ${result.passed ? 'text-ok' : 'text-muted'}`} role="status">
        {resultNote(result)}
      </p>
      <div className="border-line flex flex-col gap-2 rounded-xl border px-4 py-3">
        <span className="text-caption text-faint">Here is the version to keep</span>
        <MarkedRewrite rewrite={comparison.target} transcript={comparison.original_transcript} />
      </div>
      <div className="border-line flex flex-col gap-2 rounded-xl border border-dashed px-4 py-3">
        <span className="text-caption text-faint">What you said now</span>
        <p className="text-body text-foreground m-0" data-word-lookup>
          {comparison.retry_transcript}
        </p>
        <PhraseChecks checks={comparison.words_to_take} label="Words to take" />
        <PhraseChecks checks={comparison.corrections} label="Corrected fragments" />
      </div>
    </div>
  );
}
