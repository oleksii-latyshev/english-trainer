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
import { Notice } from '@/shared/ui/notice';
import { MISTAKES_PATH } from '../../helpers/app-paths';
import {
  selfTalkClockAtom,
  selfTalkLimitAtom,
  selfTalkStateAtom,
  selfTalkWatcherAtom,
} from '../../model/self-talk';
import { usePanelCommands } from '../../model/use-panel';
import { AnswerMic } from '../answer-mic';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

function Speaking() {
  const clock = useAtomValue(selfTalkClockAtom);
  const overview = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)));
  const question = overview?.self_talk_question ?? 'What are you doing right now?';
  return (
    <>
      <InfoCard label="Say it out loud" tone="accent">
        <p className="text-body m-0">
          {question} The task, the next step, what is in the way. Eva picks one or two things to
          fix.
        </p>
      </InfoCard>
      {clock !== null && (
        <p aria-live="off" className="text-muted m-0 text-center text-sm tabular-nums">
          {clock.label}
        </p>
      )}
      <AnswerMic hint="Tap the mic and talk for up to a minute" untilStopped />
    </>
  );
}

function Fix({ fix, index }: { fix: SelfTalkFix; index: number }) {
  const calque = useShownCalque(fix.calque);
  return (
    <InfoCard label={`Fix ${index + 1}`}>
      <p className="text-muted m-0 text-sm">You said: “{fix.said}”</p>
      <MarkedRewrite rewrite={fix.better} transcript={fix.said} />
      <p className="text-muted leading-copy m-0 text-sm">{fix.why}</p>
      {calque && <CalqueNote {...calque} />}
      <ContrastPair lines={fix.contrast} />
    </InfoCard>
  );
}

function Fixes({ fixes }: { fixes: readonly SelfTalkFix[] }) {
  const commands = usePanelCommands();
  if (fixes.length === 0) {
    return (
      <>
        <InfoCard label="Nothing to fix" tone="ok">
          <p className="text-body m-0">That sounded natural. Keep talking to yourself like this.</p>
        </InfoCard>
        <Button onClick={commands.home} tone="secondary">
          Done
        </Button>
      </>
    );
  }
  return (
    <>
      {fixes.map((fix, index) => (
        <Fix fix={fix} index={index} key={fix.said} />
      ))}
      <p className="text-faint m-0 px-1 text-xs">Saved to Mistakes for review.</p>
      <div className="flex items-center gap-2">
        <Button className="flex-1" onClick={commands.home} tone="secondary">
          Done
        </Button>
        <Button className="flex-1" onClick={() => commands.openApp(MISTAKES_PATH)} tone="quiet">
          Open Mistakes
        </Button>
      </div>
    </>
  );
}

function Body() {
  const commands = usePanelCommands();
  const state = useAtomValue(selfTalkStateAtom);
  switch (state.tag) {
    case 'speaking':
      return <Speaking />;
    case 'finding':
      return (
        <Notice role="status" tone="quiet">
          Eva is picking one or two fixes. You can close the panel: they will be saved to Mistakes.
        </Notice>
      );
    case 'done':
      return <Fixes fixes={state.fixes} />;
    case 'failed':
      return (
        <>
          <Notice role="alert" tone="warn">
            {state.message}
          </Notice>
          <Button onClick={() => commands.retrySelfTalk(state.transcript)} tone="secondary">
            Try again
          </Button>
        </>
      );
  }
}

export function SelfTalkView() {
  useAtomMount(selfTalkWatcherAtom);
  useAtomMount(selfTalkLimitAtom);
  return (
    <PanelFrame subtitle="One minute about what you're doing" title="Self-talk">
      <Body />
      <PanelFooter />
    </PanelFrame>
  );
}
