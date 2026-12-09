import { useAtom } from '@effect/atom-react';
import type { FormEvent, ReactNode } from 'react';
import { Button } from '@/shared/ui/button';
import { Textarea } from '@/shared/ui/textarea';
import { draftAtom } from '../../model/atoms';

type Props = {
  said: string;
  draftKey: string;
  isSaving: boolean;
  onSubmit: (answer: string) => void;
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
  const value = draft[0] ?? said;

  function submit(event: FormEvent) {
    event.preventDefault();
    if (value.trim() !== '' && !isSaving) onSubmit(value.trim());
  }

  return (
    <form className="flex w-full max-w-xl flex-col items-center gap-6" onSubmit={submit}>
      <Textarea
        aria-label="Your corrected sentence"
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
