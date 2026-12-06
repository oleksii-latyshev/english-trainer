import { useAtom } from '@effect/atom-react';
import { type FormEvent, useId } from 'react';
import type { PhraseDrillItem } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import { fillDraftAtom } from '../../model/run';

type Props = {
  item: PhraseDrillItem;
  draftKey: string;
  filled: string | null;
  isSaving: boolean;
  onSubmit: (answer: string) => void;
};

const GAP =
  'border-accent text-accent inline-block min-w-40 border-b-2 px-2 text-center font-semibold';

export function FillStep({ item, draftKey, filled, isSaving, onSubmit }: Props) {
  const inputId = useId();
  const [draft, setDraft] = useAtom(fillDraftAtom(draftKey));
  const answer = draft.trim();
  function submit(event: FormEvent) {
    event.preventDefault();
    if (answer !== '' && !isSaving) onSubmit(answer);
  }
  return (
    <>
      <p className="text-muted m-0">
        Type the phrase that fits. Change its form if the sentence needs it.
      </p>
      <p className="m-0 text-2xl leading-relaxed whitespace-pre-wrap" data-word-lookup>
        {item.gap_before}
        <span className={GAP}>{filled ?? ' '}</span>
        {item.gap_after}
      </p>
      {filled === null && (
        <form className="flex items-end gap-3" onSubmit={submit}>
          <label className="flex flex-1 flex-col gap-1.5" htmlFor={inputId}>
            <span className="text-caption text-muted font-semibold">The missing words</span>
            <Input
              autoComplete="off"
              className="h-11 w-full font-sans text-base"
              disabled={isSaving}
              id={inputId}
              onChange={(event) => setDraft(event.target.value)}
              value={draft}
            />
          </label>
          <Button disabled={answer === ''} pending={isSaving} tone="primary" type="submit">
            Check
          </Button>
        </form>
      )}
    </>
  );
}
