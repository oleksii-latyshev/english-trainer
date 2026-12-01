import { Button } from '@/shared/ui/button';

type Props = {
  options: readonly string[];
  isSaving: boolean;
  onSubmit: (answer: string) => void;
};

export function ChooseAnswer({ options, isSaving, onSubmit }: Props) {
  return (
    <div className="flex w-full max-w-xl flex-col gap-2">
      {options.map((option) => (
        <Button
          className="h-auto justify-start py-3 text-left whitespace-normal"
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
