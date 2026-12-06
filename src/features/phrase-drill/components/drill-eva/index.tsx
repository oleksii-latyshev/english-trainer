import { useAtomValue } from '@effect/atom-react';
import type { ReactNode } from 'react';
import { evaStageAtom } from '@/core/eva-growth';
import { Eva } from '@/shared/ui/eva';
import { GlassPanel } from '@/shared/ui/glass-panel';

type Props = { text: string; label: string; children?: ReactNode };

export function DrillEva({ text, label, children }: Props) {
  const stage = useAtomValue(evaStageAtom);
  return (
    <div className="flex flex-col items-center gap-3">
      <Eva decorative mood="curious" size={120} stage={stage} />
      <GlassPanel aria-label={label} className="flex items-center gap-3 rounded-2xl px-5 py-3">
        <p className="text-body m-0" data-word-lookup>
          {text}
        </p>
        {children}
      </GlassPanel>
    </div>
  );
}
