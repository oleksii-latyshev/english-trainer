import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { missedCount, missedLabel } from '../../helpers/run-copy';
import type { SpokenPartView, WorkFeedbackView } from '../../types';

type Props = {
  feedback: WorkFeedbackView;
  results: readonly SpokenPartView[];
  onAnother: () => void;
  onDone: () => void;
  onNext?: () => void;
};

export function DoneStep({ feedback, results, onAnother, onDone, onNext }: Props) {
  return (
    <GlassPanel
      aria-label="Write for work summary"
      className="flex w-full max-w-3xl flex-col gap-4 px-8 py-6"
    >
      <h2 className="m-0 text-2xl font-bold">You wrote it and said it.</h2>
      <p className="text-muted m-0">
        Next time you write this kind of message, start from the better version.
      </p>
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {feedback.parts.map((part, index) => {
          const result = results[index];
          return (
            <li
              className="border-line flex min-h-12 items-center gap-3 rounded-xl border px-4 py-2"
              key={part}
            >
              <span className="min-w-0 flex-1" data-word-lookup>
                {part}
              </span>
              {result && (
                <Chip tone={missedCount(result) === 0 ? 'success' : 'warning'}>
                  {missedLabel(result)}
                </Chip>
              )}
            </li>
          );
        })}
      </ul>
      <div className="flex flex-wrap gap-2">
        <Button onClick={onAnother} tone={onNext ? 'secondary' : 'primary'}>
          Write another
        </Button>
        {onNext ? (
          <Button onClick={onNext} tone="primary">
            Next
          </Button>
        ) : (
          <Button onClick={onDone} tone="secondary">
            Done
          </Button>
        )}
      </div>
    </GlassPanel>
  );
}
