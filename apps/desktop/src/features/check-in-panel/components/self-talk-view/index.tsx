import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { checkInOverviewAtom, type SelfTalkFix } from '@/core/check-in';
import { useShownCalque } from '@/core/translation-settings';
import { Button } from '@/shared/ui/button';
import { CalqueNote } from '@/shared/ui/calque-note';
import { ContrastPair } from '@/shared/ui/contrast-pair';
import { InfoCard } from '@/shared/ui/info-card';
import { MarkedRewrite } from '@/shared/ui/marked-rewrite';
import { MISTAKES_PATH } from '../../helpers/app-paths';
import {
  selfTalkClockAtom,
  selfTalkLimitAtom,
  selfTalkStateAtom,
  selfTalkWatcherAtom,
} from '../../model/self-talk';
import { usePanelCommands } from '../../model/use-panel';
import { CardActions } from '../check-in-card/actions';
import { AnswerControls } from '../check-in-card/answer-controls';
import { CardFrame } from '../check-in-card/card-frame';
import { Cue } from '../check-in-card/cue';
import { CardAlert, CardNote } from '../check-in-card/note';

const KIND = 'One minute about now';
const PANEL_HINT = 'Talk for up to a minute. Eva picks one or two things to fix.';

export function useSelfTalkQuestion() {
  const overview = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)));
  return overview?.self_talk_question ?? 'What are you doing right now?';
}

type SpeakingProps = { cue: string; hint?: string; startLabel: string };

function Speaking({ cue, hint, startLabel }: SpeakingProps) {
  return (
    <>
      <Cue text={cue} />
      <AnswerControls hint={hint} startLabel={startLabel} stopLabel="Done" untilStopped />
    </>
  );
}

function Fix({ fix }: { fix: SelfTalkFix }) {
  const calque = useShownCalque(fix.calque);
  return (
    <InfoCard label="Fix">
      <p className="text-muted m-0 text-sm">You said: “{fix.said}”</p>
      <MarkedRewrite rewrite={fix.better} transcript={fix.said} />
      <p className="text-muted leading-copy m-0 text-sm">{fix.why}</p>
      {calque && <CalqueNote {...calque} />}
      <ContrastPair lines={fix.contrast} />
    </InfoCard>
  );
}

function Fixes({ fixes, onDone }: { fixes: readonly SelfTalkFix[]; onDone: () => void }) {
  const commands = usePanelCommands();
  const [first, ...others] = fixes;
  if (first === undefined) {
    return (
      <>
        <CardNote>That sounded natural. Keep talking to yourself like this.</CardNote>
        <CardActions>
          <Button className="flex-1" onClick={onDone} tone="primary">
            Done
          </Button>
        </CardActions>
      </>
    );
  }
  return (
    <>
      <Fix fix={first} />
      <CardNote>
        {others.length === 0
          ? 'Saved to Mistakes for review.'
          : `${others.length} more saved to Mistakes for review.`}
      </CardNote>
      <CardActions>
        <Button className="flex-1" onClick={onDone} tone="primary">
          Done
        </Button>
        <Button className="flex-1" onClick={() => commands.openApp(MISTAKES_PATH)} tone="secondary">
          Open Mistakes
        </Button>
      </CardActions>
    </>
  );
}

type BodyProps = SpeakingProps & { onDone: () => void; findingNote: string };

export function SelfTalkBody({ onDone, findingNote, ...speaking }: BodyProps) {
  const commands = usePanelCommands();
  const state = useAtomValue(selfTalkStateAtom);
  switch (state.tag) {
    case 'speaking':
      return <Speaking {...speaking} />;
    case 'finding':
      return <CardNote>{findingNote}</CardNote>;
    case 'done':
      return <Fixes fixes={state.fixes} onDone={onDone} />;
    case 'failed':
      return (
        <>
          <CardAlert>{state.message}</CardAlert>
          <CardActions>
            <Button
              className="flex-1"
              onClick={() => commands.retrySelfTalk(state.transcript)}
              tone="primary"
            >
              Try again
            </Button>
          </CardActions>
        </>
      );
  }
}

export function SelfTalkView() {
  const commands = usePanelCommands();
  useAtomMount(selfTalkWatcherAtom);
  useAtomMount(selfTalkLimitAtom);
  const clock = useAtomValue(selfTalkClockAtom);
  const question = useSelfTalkQuestion();
  return (
    <CardFrame kind={KIND} timer={clock?.label ?? null}>
      <SelfTalkBody
        cue={`${question} The task, the next step, what is in the way.`}
        findingNote="Eva is picking one or two fixes. You can close the panel: they will be saved to Mistakes."
        hint={PANEL_HINT}
        onDone={commands.home}
        startLabel="Start"
      />
    </CardFrame>
  );
}
