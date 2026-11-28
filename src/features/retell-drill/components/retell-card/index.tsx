import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';

type Props = { onOpen: () => void };

export function RetellCard({ onOpen }: Props) {
  return (
    <GlassPanel aria-label="Retell 4/3/2" className="flex flex-col gap-3 p-5">
      <h2 className="text-caption text-faint font-semibold">Retell 4/3/2</h2>
      <p className="text-control text-muted m-0">
        Tell one story three times, in 4, 3 and then 2 minutes. The words are already found, so you
        can speak faster and smoother.
      </p>
      <Button className="w-full" onClick={onOpen} tone="secondary">
        Start retelling
      </Button>
    </GlassPanel>
  );
}
