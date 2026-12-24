import { useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { platformWordingAtom } from '@/core/platform';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { Notice } from '@/shared/ui/notice';
import { rangeNote } from '../../helpers/progress-copy';
import { progressAtom } from '../../model/atoms';
import type { ProgressSnapshot } from '../../types';
import { ConnectorsCard } from '../connectors-card';
import { CrutchesCard } from '../crutches-card';
import { HabitsCard } from '../habits-card';
import { MistakesCard } from '../mistakes-card';
import { OwnSpeechCard } from '../own-speech-card';
import { PaceCard } from '../pace-card';
import { SpeakingCard } from '../speaking-card';

type Props = { onOpenRetell: () => void };

function ProgressBody({ progress, onOpenRetell }: Props & { progress: ProgressSnapshot }) {
  return (
    <>
      <p className="text-muted m-0">{rangeNote(progress.week_starts)}</p>
      <div className="max-narrow:grid-cols-1 grid grid-cols-2 gap-3">
        <MistakesCard progress={progress} />
        <div className="flex flex-col gap-3">
          <OwnSpeechCard progress={progress} />
          <SpeakingCard progress={progress} />
        </div>
      </div>
      <PaceCard onOpenRetell={onOpenRetell} progress={progress} />
      <HabitsCard progress={progress} />
      <CrutchesCard progress={progress} />
      <ConnectorsCard progress={progress} />
    </>
  );
}

export function ProgressSection({ onOpenRetell }: Props) {
  const result = useAtomValue(progressAtom);
  const retry = useAtomRefresh(progressAtom);
  const progress = Option.getOrNull(AsyncResult.value(result));
  const { thisDevice } = useAtomValue(platformWordingAtom);

  return (
    <div className="flex flex-col gap-3">
      <GlassPanel aria-labelledby="progress-heading" className="flex flex-col gap-2 px-7 py-6">
        <h1 className="text-2xl font-bold tracking-tight" id="progress-heading">
          Your progress
        </h1>
        <span className="text-muted">
          Week by week, counted on {thisDevice} from your own answers. Nothing is graded.
        </span>
      </GlassPanel>
      {progress !== null && <ProgressBody onOpenRetell={onOpenRetell} progress={progress} />}
      {progress === null && AsyncResult.isFailure(result) && (
        <Notice
          className="rounded-control border-line flex items-center gap-3 border"
          role="alert"
          tone="quiet"
        >
          <span className="flex-1">Your progress could not be loaded.</span>
          <Button onClick={retry} size="sm" tone="secondary">
            Retry
          </Button>
        </Notice>
      )}
      {progress === null && !AsyncResult.isFailure(result) && (
        <Notice role="status" tone="quiet">
          Loading your progress…
        </Notice>
      )}
    </div>
  );
}
