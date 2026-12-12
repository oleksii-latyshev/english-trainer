import { RegistryContext, useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext, useEffect } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import {
  entryAt,
  headLine,
  NO_PHRASES,
  PHRASE_STAGE_NAMES,
  stageIndex,
} from '../../helpers/phrase-copy';
import {
  dailyPhrasesLoadAtom,
  dailyPhrasesViewAtom,
  shownStepAtom,
} from '../../model/daily-phrases';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { DrillHeader } from '../drill-header';
import { PhrasesStage } from '../phrases-stage';
import { PhrasesSummary } from '../phrases-summary';

type Props = {
  micBlockedReason: string | null;
  onDone: () => void;
  nextLabel?: string;
};

export function PhrasesRun({ micBlockedReason, onDone, nextLabel = 'Next: Talk' }: Props) {
  useAtomMount(spokenEffectsAtom);
  useAtomMount(spokenGuardAtom);
  const registry = useContext(RegistryContext);
  useEffect(() => () => registry.set(shownStepAtom, null), [registry]);
  const load = useAtomValue(dailyPhrasesLoadAtom);
  const reload = useAtomRefresh(dailyPhrasesLoadAtom);
  const view = useAtomValue(dailyPhrasesViewAtom);
  const shown = useAtomValue(shownStepAtom);
  if (view === null) {
    if (AsyncResult.isFailure(load)) {
      return (
        <Notice
          className="rounded-control flex items-center gap-3 border"
          role="alert"
          tone="quiet"
        >
          <span className="flex-1">Could not open the phrases of the day.</span>
          <Button onClick={reload} size="sm" tone="secondary">
            Try again
          </Button>
        </Notice>
      );
    }
    return (
      <Notice role="status" tone="quiet">
        Opening the phrases of the day…
      </Notice>
    );
  }
  if (view.entries.length === 0) {
    return (
      <Notice className="rounded-control flex items-center gap-3 border" role="status" tone="quiet">
        <span className="flex-1">{NO_PHRASES}</span>
        <Button onClick={onDone} size="sm" tone="primary">
          Next
        </Button>
      </Notice>
    );
  }
  const step = shown ?? view.next;
  if (step === null)
    return <PhrasesSummary entries={view.entries} nextLabel={nextLabel} onNext={onDone} />;
  const card = entryAt(view.entries, step.position);
  if (card === undefined) return null;
  return (
    <>
      <DrillHeader
        isRetry={false}
        line={headLine(step, view.entries.length)}
        names={PHRASE_STAGE_NAMES}
        reached={stageIndex(step.stage)}
        title="Phrases of the day"
      />
      <PhrasesStage
        card={card}
        isAnswered={shown !== null}
        key={`${step.position}:${step.stage}`}
        micBlockedReason={micBlockedReason}
        step={step}
        view={view}
      />
    </>
  );
}
