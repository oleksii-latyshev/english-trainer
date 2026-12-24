import { useAtomValue } from '@effect/atom-react';
import { evaNappingAtom, evaStageAtom } from '@/core/eva-growth';
import { Eva, type EvaMood } from '@/shared/ui/eva';

type Props = { line: string; mood: EvaMood };

export function EvaLine({ line, mood }: Props) {
  const stage = useAtomValue(evaStageAtom);
  const isNapping = useAtomValue(evaNappingAtom);
  return (
    <div className="flex flex-col items-center gap-2">
      <Eva decorative mood={isNapping ? 'asleep' : mood} size={88} stage={stage} />
      <p
        className="border-line bg-surface text-body leading-copy m-0 max-w-xl rounded-2xl border px-4 py-2 text-center"
        role="status"
      >
        {line}
      </p>
    </div>
  );
}
