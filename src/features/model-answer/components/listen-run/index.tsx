import { useAtomMount } from '@effect/atom-react';
import { useState } from 'react';
import { shadowEffectsAtom, shadowGuardAtom } from '../../model/shadow';
import type { ModelAnswer } from '../../types';
import { CatchStage } from '../catch-stage';
import { ListenStage } from '../listen-stage';
import { ShadowStage } from '../shadow-stage';

type Props = { answer: ModelAnswer; micBlockedReason: string | null; onDone: () => void };

type Stage = 'listen' | 'catch' | 'shadow';

export function ListenRun({ answer, micBlockedReason, onDone }: Props) {
  useAtomMount(shadowEffectsAtom);
  useAtomMount(shadowGuardAtom);
  const [stage, setStage] = useState<Stage>('listen');
  const hasGaps = answer.gaps.length > 0;
  return (
    <div className="mx-auto flex w-full max-w-3xl flex-col items-center gap-4">
      {stage === 'listen' && (
        <ListenStage answer={answer} onNext={() => setStage(hasGaps ? 'catch' : 'shadow')} />
      )}
      {stage === 'catch' && <CatchStage answer={answer} onNext={() => setStage('shadow')} />}
      {stage === 'shadow' && (
        <ShadowStage answer={answer} micBlockedReason={micBlockedReason} onDone={onDone} />
      )}
    </div>
  );
}
