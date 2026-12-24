import { useAtomValue } from '@effect/atom-react';
import { evaNappingAtom, evaStageAtom } from '@/core/eva-growth';
import { Eva } from '@/shared/ui/eva';
import { greeting } from '../../helpers/greeting';

import { leavingClass } from '../../helpers/leaving-class';

type Props = {
  name: string;
  isLeaving: boolean;
};

export function StartGreeting({ name, isLeaving }: Props) {
  const stage = useAtomValue(evaStageAtom);
  const isNapping = useAtomValue(evaNappingAtom);
  return (
    <header className="flex flex-col items-center gap-3 text-center">
      <div
        className={`transition-transform duration-350 ease-in motion-reduce:transition-none ${isLeaving ? '-translate-y-2' : ''}`}
      >
        <Eva decorative mood={isNapping ? 'asleep' : 'happy'} size={160} stage={stage} />
      </div>
      <div className={leavingClass(isLeaving)}>
        <h1 className="text-3xl font-bold tracking-tight">
          {greeting(new Date().getHours(), name)}
        </h1>
        <p className="text-body text-muted mt-1.5">Eva is ready when you are.</p>
      </div>
    </header>
  );
}
