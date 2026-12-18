import { RegistryContext } from '@effect/atom-react';
import { X } from 'lucide-react';
import { useContext, useRef, useState } from 'react';
import { Button } from '@/shared/ui/button';
import { closeCard, foldCard } from '../../model/card';

const LONG_PRESS_MS = 500;

export function CloseControl() {
  const registry = useContext(RegistryContext);
  const [isPressed, setIsPressed] = useState(false);
  const timer = useRef<number | null>(null);

  function startPress() {
    timer.current = window.setTimeout(() => setIsPressed(true), LONG_PRESS_MS);
  }

  function endPress() {
    if (timer.current !== null) window.clearTimeout(timer.current);
    timer.current = null;
  }

  return (
    <div className="group/close relative flex" onPointerCancel={endPress} onPointerUp={endPress}>
      <div
        className={`absolute top-0 right-full pr-1 ${isPressed ? 'flex' : 'hidden group-focus-within/close:flex group-hover/close:flex'}`}
      >
        <Button
          className="h-6 px-2.5"
          onClick={() => foldCard(registry, 'busy')}
          size="sm"
          tone="quiet"
        >
          Busy 1 h
        </Button>
      </div>
      <Button
        aria-label="Later"
        className="size-6"
        iconOnly
        onClick={() => closeCard(registry)}
        onPointerDown={startPress}
        size="sm"
        tone="quiet"
      >
        <X aria-hidden="true" />
      </Button>
    </div>
  );
}
