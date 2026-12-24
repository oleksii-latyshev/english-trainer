import { useAtom, useAtomSet, useAtomValue } from '@effect/atom-react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Notice } from '@/shared/ui/notice';
import { Textarea } from '@/shared/ui/textarea';
import { MIN_WORDS, wordCount, wordCountLabel } from '../../helpers/run-copy';
import { checkFailureAtom, draftAtom } from '../../model/atoms';
import { checkMessageAtom } from '../../model/run';
import type { DayPhrase, WorkSituationView } from '../../types';
import { PhraseTicks } from '../phrase-ticks';

const ASK_ID = 'work-writing-ask';

type Props = {
  situation: WorkSituationView;
  phrases: readonly DayPhrase[];
  onAnother: () => void;
};

export function WriteStep({ situation, phrases, onAnother }: Props) {
  const [draft, setDraft] = useAtom(draftAtom);
  const failure = useAtomValue(checkFailureAtom);
  const check = useAtomSet(checkMessageAtom);
  function submit() {
    check({ situation, draft: draft.trim() });
  }
  return (
    <GlassPanel
      aria-label="Write your message"
      className="flex w-full max-w-3xl flex-col gap-4 px-8 py-6"
    >
      <h2 className="text-faint m-0 text-xs font-semibold tracking-wider uppercase">Situation</h2>
      <div className="border-line bg-quiet flex flex-col gap-1.5 rounded-2xl border px-4 py-3">
        <span className="text-caption text-muted font-semibold">{situation.from}</span>
        <p className="text-body leading-copy m-0">{situation.message}</p>
      </div>
      <p className="text-muted leading-copy m-0">
        <b className="text-foreground">What you know:</b> {situation.context}
      </p>
      <div className="flex flex-col gap-1.5">
        <span className="text-caption text-muted font-semibold" id={ASK_ID}>
          {situation.ask}
        </span>
        <Textarea
          aria-labelledby={ASK_ID}
          onChange={(event) => setDraft(event.target.value)}
          rows={6}
          spellCheck={false}
          value={draft}
        />
      </div>
      <PhraseTicks draft={draft} phrases={phrases} />
      {failure !== null && (
        <Notice className="rounded-control flex items-center gap-3 border" role="alert" tone="warn">
          <span className="flex-1">{failure}</span>
          <Button onClick={submit} size="sm" tone="secondary">
            Try again
          </Button>
        </Notice>
      )}
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-caption text-faint">{wordCountLabel(draft)}</span>
        <Button className="ml-auto" onClick={onAnother} tone="quiet">
          Another situation
        </Button>
        <Button disabled={wordCount(draft) < MIN_WORDS} onClick={submit} tone="primary">
          Check my message
        </Button>
      </div>
    </GlassPanel>
  );
}
