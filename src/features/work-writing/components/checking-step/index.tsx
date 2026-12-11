import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';

type Props = { draft: string; onCancel: () => void };

export function CheckingStep({ draft, onCancel }: Props) {
  return (
    <GlassPanel
      aria-label="Checking your message"
      className="flex w-full max-w-3xl flex-col gap-3 px-8 py-6"
    >
      <h2 className="text-faint m-0 text-xs font-semibold tracking-wider uppercase">
        Your message
      </h2>
      <p className="text-body leading-copy m-0 whitespace-pre-line">{draft}</p>
      <p className="text-muted m-0" role="status">
        Eva is reading it for correctness, tone, length and phrasing. This takes about 20 seconds.
      </p>
      <div className="flex justify-end">
        <Button onClick={onCancel} tone="quiet">
          Cancel and edit
        </Button>
      </div>
    </GlassPanel>
  );
}
