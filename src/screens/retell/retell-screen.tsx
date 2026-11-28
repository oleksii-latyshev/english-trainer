import { useAtomValue } from '@effect/atom-react';
import { evaNappingAtom, evaStageAtom } from '@/core/eva-growth';
import { RetellDrill } from '@/features/retell-drill';
import { Eva } from '@/shared/ui/eva';
import type { RetellScreenProps } from './types';

export function RetellScreen({ micBlockedReason, onOpenDebrief, onLeave }: RetellScreenProps) {
  const stage = useAtomValue(evaStageAtom);
  const isNapping = useAtomValue(evaNappingAtom);
  return (
    <div className="mx-auto flex max-w-3xl flex-col items-center gap-6">
      <header className="flex flex-col items-center gap-3 text-center">
        <Eva decorative mood={isNapping ? 'asleep' : 'curious'} size={120} stage={stage} />
        <h1 className="text-3xl font-bold tracking-tight">Retell 4/3/2</h1>
      </header>
      <div className="w-full">
        <RetellDrill
          micBlockedReason={micBlockedReason}
          onLeave={onLeave}
          onOpenDebrief={onOpenDebrief}
        />
      </div>
    </div>
  );
}
