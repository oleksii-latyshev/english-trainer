import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { practiceErrorAtom, practiceStateAtom } from '@/core/practice-session';
import { pendingReplyAtom, sendFailureAtom, sendPendingAtom } from '@/core/practice-turn';
import { Button } from '@/shared/ui/button';
import { ChatBubble } from '@/shared/ui/chat-bubble';
import { Notice } from '@/shared/ui/notice';
import { debriefPath } from '../../helpers/app-paths';
import {
  isTalkLive,
  talkBlockedAtom,
  talkBubblesAtom,
  talkClockAtom,
  talkEffectsAtom,
  talkOwnerAtom,
  talkRetryTextAtom,
} from '../../model/talk';
import { usePanelCommands } from '../../model/use-panel';
import { AnswerMic } from '../answer-mic';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

const SHOWN_BUBBLES = 4;

function Conversation() {
  const bubbles = useAtomValue(talkBubblesAtom);
  const isSending = useAtomValue(sendPendingAtom);
  const pending = useAtomValue(pendingReplyAtom);
  return (
    <div aria-label="Conversation" className="flex flex-col gap-2" role="log">
      {bubbles.slice(-SHOWN_BUBBLES).map((bubble) => (
        <ChatBubble
          author={bubble.from === 'eva' ? 'Eva' : 'You'}
          key={bubble.id}
          side={bubble.from === 'eva' ? 'start' : 'end'}
        >
          {bubble.text}
        </ChatBubble>
      ))}
      {isSending && (
        <ChatBubble author="Eva" side="start">
          {pending?.text || '…'}
        </ChatBubble>
      )}
    </div>
  );
}

function LiveTalk() {
  const commands = usePanelCommands();
  const clock = useAtomValue(talkClockAtom);
  const state = useAtomValue(practiceStateAtom);
  const isSending = useAtomValue(sendPendingAtom);
  const failure = useAtomValue(sendFailureAtom);
  const retryText = useAtomValue(talkRetryTextAtom);
  const isFinishing = state.tag === 'finishing';
  const hint = clock === null ? 'Tap to send' : `${clock.label} · tap to send`;
  return (
    <>
      <Conversation />
      {failure !== undefined && (
        <Notice role="alert" tone="warn">
          {failure.message}
          {retryText !== null && (
            <Button
              className="mt-2"
              onClick={() => commands.retryTalk(retryText)}
              size="sm"
              tone="secondary"
            >
              Try again
            </Button>
          )}
        </Notice>
      )}
      <AnswerMic hint={hint} isDisabled={isSending || isFinishing} untilStopped={false} />
      <Button
        className="self-center"
        onClick={commands.finishTalk}
        pending={isFinishing}
        tone="secondary"
      >
        Finish
      </Button>
      <p className="text-faint m-0 text-center text-xs">
        Your answers get the usual Debrief after you finish.
      </p>
    </>
  );
}

function FinishedTalk({ sessionId }: { sessionId: number }) {
  const commands = usePanelCommands();
  return (
    <>
      <Notice role="status" tone="plain">
        That counts toward Memory and Progress like any practice.
      </Notice>
      <Button onClick={() => commands.openApp(debriefPath(sessionId))} tone="primary">
        See the Debrief
      </Button>
      <Button onClick={commands.home} tone="secondary">
        Back to check-ins
      </Button>
    </>
  );
}

function TalkBody() {
  const commands = usePanelCommands();
  const state = useAtomValue(practiceStateAtom);
  const isOwner = useAtomValue(talkOwnerAtom);
  const isBlocked = useAtomValue(talkBlockedAtom);
  const error = useAtomValue(practiceErrorAtom);
  if (isBlocked) {
    return (
      <>
        <Notice role="status" tone="plain">
          You're in a conversation in the app. Finish it there first.
        </Notice>
        <Button onClick={() => commands.openApp()} tone="primary">
          Open app
        </Button>
      </>
    );
  }
  if (isOwner && state.tag === 'completed') {
    return <FinishedTalk sessionId={state.summary.session_id} />;
  }
  if (isOwner && isTalkLive(state)) return <LiveTalk />;
  if (error !== '') {
    return (
      <>
        <Notice role="alert" tone="warn">
          {error}
        </Notice>
        <Button onClick={commands.openTalk} tone="secondary">
          Try again
        </Button>
      </>
    );
  }
  return (
    <Notice role="status" tone="quiet">
      Starting the conversation…
    </Notice>
  );
}

export function TalkView() {
  useAtomMount(talkEffectsAtom);
  return (
    <PanelFrame subtitle="About 2 minutes with Eva" title="Small talk">
      <TalkBody />
      <PanelFooter />
    </PanelFrame>
  );
}
