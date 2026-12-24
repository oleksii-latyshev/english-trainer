import { RegistryContext, useAtomMount, useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { useContext, useEffect } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import {
  EARLIER_TITLE,
  earlierLine,
  entryAt,
  headLine,
  NO_PHRASES,
  PHRASE_STAGE_NAMES,
  stageIndex,
} from '../../helpers/phrase-copy';
import {
  dailyPhrasesLoadAtom,
  dailyPhrasesViewAtom,
  shownEarlierAtom,
  shownStepAtom,
} from '../../model/daily-phrases';
import { spokenEffectsAtom, spokenGuardAtom } from '../../model/spoken';
import { DrillHeader } from '../drill-header';
import { EarlierPhrase } from '../earlier-phrase';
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
  useEffect(
    () => () => {
      registry.set(shownStepAtom, null);
      registry.set(shownEarlierAtom, null);
    },
    [registry],
  );
  const load = useAtomValue(dailyPhrasesLoadAtom);
  const reload = useAtomRefresh(dailyPhrasesLoadAtom);
  const view = useAtomValue(dailyPhrasesViewAtom);
  const shown = useAtomValue(shownStepAtom);
  const shownEarlier = useAtomValue(shownEarlierAtom);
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
  const earlierIndex = view.earlier.findIndex((phrase) =>
    shownEarlier === null ? phrase.result === null : phrase.position === shownEarlier,
  );
  const earlier = view.earlier[earlierIndex];
  if (earlier !== undefined) {
    return (
      <>
        <DrillHeader
          isRetry={false}
          line={earlierLine(earlierIndex, view.earlier.length)}
          names={view.earlier.map((phrase) => `${phrase.position + 1}`)}
          reached={earlierIndex}
          title={EARLIER_TITLE}
        />
        <EarlierPhrase
          key={earlier.position}
          micBlockedReason={micBlockedReason}
          phrase={earlier}
        />
      </>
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
