import { useAtom } from '@effect/atom-react';
import { Captions as CaptionsIcon } from 'lucide-react';
import { Button } from '@/shared/ui/button';
import { captionsShownAtom } from '../../model/atoms';

export function CaptionsToggle() {
  const [isShown, setShown] = useAtom(captionsShownAtom);
  return (
    <Button
      aria-pressed={isShown}
      className="aria-pressed:border-accent-line aria-pressed:bg-accent-soft"
      onClick={() => setShown(!isShown)}
      size="lg"
      tone="secondary"
    >
      <CaptionsIcon aria-hidden="true" />
      Captions
    </Button>
  );
}
