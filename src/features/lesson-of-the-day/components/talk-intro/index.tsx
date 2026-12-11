import { Mic } from 'lucide-react';
import { Button } from '@/shared/ui/button';

type Props = {
  summary: string;
  hasOpenConversation: boolean;
  isFixSkipped: boolean;
  isDisabled: boolean;
  error: string;
  onTalk: () => void;
};

export function TalkIntro({
  summary,
  hasOpenConversation,
  isFixSkipped,
  isDisabled,
  error,
  onTalk,
}: Props) {
  return (
    <section aria-label="Talk step" className="flex flex-col items-center gap-4 text-center">
      <h2 className="m-0 text-2xl font-bold">Talk to Eva</h2>
      <p className="text-muted leading-copy m-0 max-w-105">
        {summary}. Your Debrief and Lock it in come right after.
      </p>
      <Button disabled={isDisabled} onClick={onTalk} tone="primary">
        <Mic aria-hidden="true" />
        {hasOpenConversation ? 'Continue' : 'Talk to Eva'}
      </Button>
      {error && (
        <p className="text-caption text-warn-text m-0" role="alert">
          {error}
        </p>
      )}
      {isFixSkipped && (
        <p className="text-caption text-faint m-0">
          Nothing from earlier days needs fixing, so the lesson starts here.
        </p>
      )}
    </section>
  );
}
