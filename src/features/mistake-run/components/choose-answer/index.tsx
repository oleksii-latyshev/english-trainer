import { Button } from '@/shared/ui/button';

type Props = {
  context?: { before: string; after: string } | null;
  options: readonly string[];
  isSaving: boolean;
  onSubmit: (answer: string) => void;
};

const PUNCTUATION = /^[.,;:!?)]/;

export function ChooseAnswer({ context, options, isSaving, onSubmit }: Props) {
  return (
    <div className="flex w-full max-w-xl flex-col items-center gap-2">
      {context && (
        <p className="text-body leading-copy m-0 mb-3 text-center" data-word-lookup>
          {context.before}{' '}
          <span
            aria-label="blank"
            className="border-faint inline-block h-4 w-16 border-b-2 align-baseline"
            role="img"
          />
          {PUNCTUATION.test(context.after) ? '' : ' '}
          {context.after}
        </p>
      )}
      {options.map((option) => (
        <Button
          className="h-auto w-full justify-center py-3 text-center whitespace-normal"
          disabled={isSaving}
          key={option}
          onClick={() => onSubmit(option)}
          tone="secondary"
        >
          {option}
        </Button>
      ))}
    </div>
  );
}
