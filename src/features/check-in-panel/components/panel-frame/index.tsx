import { useAtomValue } from '@effect/atom-react';
import { ChevronLeft, X } from 'lucide-react';
import type { ReactNode } from 'react';
import { evaStageAtom } from '@/core/eva-growth';
import { Button } from '@/shared/ui/button';
import { Eva } from '@/shared/ui/eva';
import { usePanelCommands } from '../../model/use-panel';

type Props = {
  title: string;
  subtitle?: string;
  isHome?: boolean;
  children: ReactNode;
};

export function PanelFrame({ title, subtitle, isHome = false, children }: Props) {
  const commands = usePanelCommands();
  const stage = useAtomValue(evaStageAtom);
  return (
    <div className="bg-background text-foreground flex h-screen flex-col gap-3 overflow-hidden p-4">
      <header className="flex items-center gap-3">
        {isHome ? (
          <Eva decorative mood="happy" size={44} stage={stage} />
        ) : (
          <Button
            aria-label="Back to check-ins"
            iconOnly
            onClick={commands.home}
            size="sm"
            tone="quiet"
          >
            <ChevronLeft aria-hidden="true" />
          </Button>
        )}
        <div className="flex min-w-0 flex-1 flex-col">
          <h1 className="m-0 truncate text-lg font-bold">{title}</h1>
          {subtitle && <p className="text-muted m-0 text-xs">{subtitle}</p>}
        </div>
        <Button aria-label="Close" iconOnly onClick={commands.hide} size="sm" tone="quiet">
          <X aria-hidden="true" />
        </Button>
      </header>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">{children}</div>
    </div>
  );
}
