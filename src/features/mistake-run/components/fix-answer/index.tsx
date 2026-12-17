import { useAtom } from '@effect/atom-react';
import type { FormEvent, ReactNode } from 'react';
import type { InputKind } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { Textarea } from '@/shared/ui/textarea';
import { draftAtom, heardAtom } from '../../model/atoms';

type Props = {
  said: string;
  draftKey: string;
  isSaving: boolean;
  onSubmit: (answer: string, input: InputKind) => void;
  submitLabel?: string;
  extra?: ReactNode;
};

export function FixAnswer({
  said,
  draftKey,
  isSaving,
  onSubmit,
  submitLabel = 'Submit',
  extra,
}: Props) {
  const [draft, setDraft] = useAtom(draftAtom(draftKey));
  const [heard, setHeard] = useAtom(heardAtom(draftKey));
  const isHeard = heard !== '';
  const value = draft[0] ?? said;

  function submit(event: FormEvent) {
    event.preventDefault();
    const answer = value.trim();
    if (answer === '' || isSaving) return;
    if (isHeard) setHeard(answer);
    onSubmit(answer, isHeard ? 'spoken' : 'typed');
  }

  return (
    <form className="flex w-full max-w-xl flex-col items-center gap-6" onSubmit={submit}>
      <Textarea
        aria-label={isHeard ? 'What we heard — edit if needed' : 'Your corrected sentence'}
        disabled={isSaving}
        onChange={(event) => setDraft([event.target.value])}
        rows={3}
        value={value}
      />
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Button
          disabled={value.trim() === '' || isSaving}
          pending={isSaving}
          tone="primary"
          type="submit"
        >
          {submitLabel}
        </Button>
        {extra}
      </div>
    </form>
  );
}
