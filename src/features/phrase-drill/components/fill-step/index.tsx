import { useAtom } from '@effect/atom-react';
import { type FormEvent, useId } from 'react';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import { fillDraftAtom } from '../../model/run';

type Props = {
  intro: string;
  before: string;
  after: string;
  draftKey: string;
  filled: string | null;
  isSaving: boolean;
  startsWith?: string;
  onSubmit: (answer: string) => void;
  onShow?: () => void;
};

const GAP =
  'border-accent text-accent inline-block min-w-40 border-b-2 px-2 text-center font-semibold';

export function FillStep({
  intro,
  before,
  after,
  draftKey,
  filled,
  isSaving,
  startsWith,
  onSubmit,
  onShow,
}: Props) {
  const inputId = useId();
  const [draft, setDraft] = useAtom(fillDraftAtom(draftKey));
  const answer = draft.trim();
  function submit(event: FormEvent) {
    event.preventDefault();
    if (answer !== '' && !isSaving) onSubmit(answer);
  }
  return (
    <>
      <p className="text-muted m-0">{intro}</p>
      <p className="m-0 text-2xl leading-relaxed whitespace-pre-wrap" data-word-lookup>
        {before}
        <span className={GAP}>{filled ?? ' '}</span>
        {after}
      </p>
      {startsWith && filled === null && (
        <p className="text-caption text-muted m-0">Starts with: {startsWith}</p>
      )}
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
          {onShow && (
            <Button disabled={isSaving} onClick={onShow} tone="secondary">
              Show me
            </Button>
          )}
          <Button disabled={answer === ''} pending={isSaving} tone="primary" type="submit">
            Check
          </Button>
        </form>
      )}
    </>
  );
}
