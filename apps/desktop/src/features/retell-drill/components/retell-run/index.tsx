import { RegistryContext } from '@effect/atom-react';
import { useContext } from 'react';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { ProgressBar } from '@/shared/ui/progress-bar';
import { countdownLabel, roundLabel } from '../../helpers/round-plan';
import { finishRoundEarly } from '../../model/drill';
import type { DrillPhase } from '../../types';

type RunPhase = Exclude<DrillPhase, { tag: 'idle' | 'done' | 'failed' }>;

type Props = { phase: RunPhase };

const STATUS = {
  announcing: 'Eva is giving the next line…',
  transcribing: 'Transcribing locally…',
  saving: 'Working out your result…',
} as const;

export function RetellRun({ phase }: Props) {
  const registry = useContext(RegistryContext);
  return (
    <GlassPanel
      aria-label="Retelling in progress"
      className="flex flex-col items-center gap-5 px-8 py-8 text-center"
    >
      {phase.tag !== 'saving' && (
        <h2 className="m-0 text-xl font-bold">{roundLabel(phase.plan, phase.round)}</h2>
      )}
      {phase.tag === 'recording' ? (
        <>
          <p
            aria-label="Time left in this round"
            className="m-0 text-6xl font-bold tabular-nums"
            role="timer"
          >
            {countdownLabel(phase.limitMs - phase.elapsedMs)}
          </p>
          <ProgressBar label="Round progress" max={phase.limitMs} value={phase.elapsedMs} />
          <p className="text-muted m-0" role="status">
            Recording. Tell your story, I am listening.
          </p>
          <Button onClick={() => finishRoundEarly(registry)} tone="quiet">
            Finish this round
          </Button>
        </>
      ) : (
        <p className="text-muted m-0" role="status">
          {STATUS[phase.tag]}
        </p>
      )}
    </GlassPanel>
  );
}
