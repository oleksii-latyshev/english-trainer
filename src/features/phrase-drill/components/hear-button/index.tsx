import { RegistryContext } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';

type Props = { text: string; label: string; showLabel?: boolean };

export function HearButton({ text, label, showLabel = false }: Props) {
  const registry = useContext(RegistryContext);
  return (
    <Button
      aria-label={showLabel ? undefined : label}
      iconOnly={!showLabel}
      onClick={() => createPlayback(registry).play(text)}
      size="sm"
      tone="quiet"
    >
      <Volume2 aria-hidden="true" />
      {showLabel && label}
    </Button>
  );
}
