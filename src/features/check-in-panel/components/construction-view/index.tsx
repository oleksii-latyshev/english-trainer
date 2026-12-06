import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { Volume2 } from 'lucide-react';
import { useContext } from 'react';
import { type ConstructionCard, checkInOverviewAtom } from '@/core/check-in';
import { createPlayback } from '@/core/speech';
import { Button } from '@/shared/ui/button';
import { InfoCard } from '@/shared/ui/info-card';
import { Notice } from '@/shared/ui/notice';
import { markConstruction } from '../../helpers/highlight';
import {
  constructionErrorAtom,
  constructionOutcomeAtom,
  constructionWatcherAtom,
} from '../../model/construction';
import { usePanelCommands } from '../../model/use-panel';
import { AnswerMic } from '../answer-mic';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

function Example({ card }: { card: ConstructionCard }) {
  return (
    <InfoCard label="Example">
      <p className="text-body m-0">
        {markConstruction(card.text, card.example).map((fragment, index) =>
          fragment.isMarked ? (
            // biome-ignore lint/suspicious/noArrayIndexKey: fragments are a fixed split of one sentence.
            <mark className="text-accent-text bg-transparent font-semibold" key={index}>
              {fragment.text}
            </mark>
          ) : (
            // biome-ignore lint/suspicious/noArrayIndexKey: fragments are a fixed split of one sentence.
            <span key={index}>{fragment.text}</span>
          ),
        )}
      </p>
    </InfoCard>
  );
}

function Attempt({ card }: { card: ConstructionCard }) {
  const commands = usePanelCommands();
  const outcome = useAtomValue(constructionOutcomeAtom);
  const error = useAtomValue(constructionErrorAtom);
  if (outcome?.used) {
    return (
      <>
        <InfoCard label="Saved to Memory" tone="ok">
          <p className="text-body m-0">“{outcome.sentence}”</p>
        </InfoCard>
        <Button onClick={commands.home} tone="secondary">
          Done
        </Button>
      </>
    );
  }
  return (
    <>
      {outcome !== null && (
        <InfoCard label="Try again">
          <p className="text-body m-0">Not quite — try once more with “{card.text}”</p>
        </InfoCard>
      )}
      {error !== '' && (
        <Notice role="alert" tone="warn">
          {error}
        </Notice>
      )}
      <AnswerMic hint="Tap the mic, say it, tap again" untilStopped />
    </>
  );
}

export function ConstructionView() {
  const registry = useContext(RegistryContext);
  useAtomMount(constructionWatcherAtom);
  const card = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)))?.construction;
  return (
    <PanelFrame subtitle="Today's construction" title="A construction">
      {card === undefined ? (
        <Notice role="status" tone="quiet">
          Loading today's construction…
        </Notice>
      ) : (
        <>
          <InfoCard label="Today" tone="accent">
            <p className="m-0 text-2xl font-bold">{card.text}</p>
            <Button
              className="mt-1 self-start"
              onClick={() => createPlayback(registry).play(card.example)}
              size="sm"
              tone="secondary"
            >
              <Volume2 aria-hidden="true" />
              Hear it
            </Button>
          </InfoCard>
          <InfoCard label="Means">
            <p className="text-body m-0">{card.meaning}</p>
          </InfoCard>
          <InfoCard label="Use it when">
            <p className="text-body m-0">{card.when}</p>
          </InfoCard>
          <Example card={card} />
          <h2 className="m-0 text-sm font-semibold">Say a sentence of your own with it</h2>
          <Attempt card={card} />
        </>
      )}
      <PanelFooter />
    </PanelFrame>
  );
}
