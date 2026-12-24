import { ArrowRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';

type Props = {
  icon: ReactNode;
  title: string;
  description: string;
  onOpen?: () => void;
  children?: ReactNode;
};

export function PracticeTile({ icon, title, description, onOpen, children }: Props) {
  return (
    <GlassPanel aria-label={title} className="flex min-w-0 flex-col gap-3 p-4">
      <div className="flex items-center gap-2.5">
        <span aria-hidden="true" className="text-accent-text flex-none">
          {icon}
        </span>
        <h3 className="text-control m-0 font-bold">{title}</h3>
      </div>
      <p className="text-caption text-muted leading-copy m-0 flex-1">{description}</p>
      <div className="flex flex-wrap gap-2">
        {onOpen && (
          <Button onClick={onOpen} size="sm" tone="secondary">
            Open<span className="sr-only"> {title}</span>
            <ArrowRight aria-hidden="true" />
          </Button>
        )}
        {children}
      </div>
    </GlassPanel>
  );
}
