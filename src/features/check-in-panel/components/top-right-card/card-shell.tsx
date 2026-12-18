import { RegistryContext, useAtomValue } from '@effect/atom-react';
import { type ReactNode, useContext, useEffect, useRef } from 'react';
import { evaStageAtom } from '@/core/eva-growth';
import { Eva } from '@/shared/ui/eva';
import { offerShare } from '../../helpers/offer-timer';
import { cardHoverAtom, fitCardAtom, offerRemainingAtom, offerRunningAtom } from '../../model/card';
import { CloseControl } from './close-control';

type Props = { kind: string; timer: string | null; children: ReactNode };

export function useFitCard(root: React.RefObject<HTMLDivElement | null>) {
  const registry = useContext(RegistryContext);
  useEffect(() => {
    const element = root.current;
    if (element === null) return;
    let fitted = 0;
    const observer = new ResizeObserver(() => {
      const height = Math.ceil(element.getBoundingClientRect().height);
      if (height === fitted) return;
      fitted = height;
      registry.set(fitCardAtom, height);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [registry, root]);
}

function OfferLine() {
  const isRunning = useAtomValue(offerRunningAtom);
  const remaining = useAtomValue(offerRemainingAtom);
  if (!isRunning) return null;
  return (
    <span
      aria-hidden="true"
      className="bg-accent absolute bottom-0 left-0 h-0.75"
      data-testid="offer-line"
      style={{ width: `${offerShare(remaining)}%` }}
    />
  );
}

export function CardShell({ kind, timer, children }: Props) {
  const registry = useContext(RegistryContext);
  const stage = useAtomValue(evaStageAtom);
  const root = useRef<HTMLDivElement>(null);
  useFitCard(root);
  return (
    <div
      className="bg-surface text-foreground rounded-card relative flex w-full flex-col gap-3 overflow-hidden p-4"
      onPointerEnter={() => registry.set(cardHoverAtom, true)}
      onPointerLeave={() => registry.set(cardHoverAtom, false)}
      ref={root}
    >
      <header className="flex h-6 items-center gap-2">
        <Eva decorative mood="happy" size={16} stage={stage} />
        <h1 className="text-muted m-0 flex-1 truncate text-xs font-semibold">{kind}</h1>
        {timer !== null && (
          <span aria-live="off" className="text-muted text-xs tabular-nums">
            {timer}
          </span>
        )}
        <CloseControl />
      </header>
      {children}
      <OfferLine />
    </div>
  );
}
