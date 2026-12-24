import { ChevronLeft } from 'lucide-react';
import { Button } from '@/shared/ui/button';

type Props = {
  kind: string;
  timer?: string | null;
  onBack?: () => void;
};

export function CardHeader({ kind, timer = null, onBack }: Props) {
  return (
    <header className="flex h-6 items-center gap-2">
      {onBack !== undefined && (
        <Button
          aria-label="Back to check-ins"
          className="size-6"
          iconOnly
          onClick={onBack}
          size="sm"
          tone="quiet"
        >
          <ChevronLeft aria-hidden="true" />
        </Button>
      )}
      <h1 className="text-muted m-0 flex-1 truncate text-xs font-semibold">{kind}</h1>
      {timer !== null && (
        <span aria-live="off" className="text-muted text-xs tabular-nums">
          {timer}
        </span>
      )}
    </header>
  );
}
