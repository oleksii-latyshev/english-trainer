import { RegistryContext } from '@effect/atom-react';
import { type ReactNode, useContext, useEffect, useRef } from 'react';
import { fitPanelAtom, hidePanelAtom } from '../../model/commands';

type Props = { children: ReactNode };

export function PanelFrame({ children }: Props) {
  const registry = useContext(RegistryContext);
  const root = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const element = root.current;
    if (element === null) return;
    let fitted = 0;
    const observer = new ResizeObserver(() => {
      const height = Math.ceil(element.getBoundingClientRect().height);
      if (height === fitted) return;
      fitted = height;
      registry.set(fitPanelAtom, height);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [registry]);

  useEffect(() => {
    function closeOnEscape(event: KeyboardEvent) {
      if (event.key === 'Escape') registry.set(hidePanelAtom, undefined);
    }
    window.addEventListener('keydown', closeOnEscape);
    return () => window.removeEventListener('keydown', closeOnEscape);
  }, [registry]);

  return (
    <div
      className="bg-surface text-foreground rounded-card flex w-full flex-col gap-3 overflow-hidden p-4"
      ref={root}
    >
      {children}
    </div>
  );
}
