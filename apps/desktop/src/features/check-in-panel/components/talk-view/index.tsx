import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { practiceErrorAtom, practiceStateAtom } from '@/core/practice-session';
import { pendingReplyAtom, sendFailureAtom, sendPendingAtom } from '@/core/practice-turn';
import { Button } from '@/shared/ui/button';
import { ChatBubble } from '@/shared/ui/chat-bubble';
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
import { CardActions } from '../check-in-card/actions';
import { AnswerControls } from '../check-in-card/answer-controls';
import { CardFrame } from '../check-in-card/card-frame';
import { CardAlert, CardNote } from '../check-in-card/note';

const SHOWN_BUBBLES = 2;

function Conversation() {
  const bubbles = useAtomValue(talkBubblesAtom);
  const isSending = useAtomValue(sendPendingAtom);
  const pending = useAtomValue(pendingReplyAtom);
  return (
    <div aria-label="Conversation" className="flex flex-col gap-2 overflow-hidden" role="log">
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
  const state = useAtomValue(practiceStateAtom);
  const isSending = useAtomValue(sendPendingAtom);
  const failure = useAtomValue(sendFailureAtom);
  const retryText = useAtomValue(talkRetryTextAtom);
  const isFinishing = state.tag === 'finishing';
  return (
    <>
      <Conversation />
      {failure !== undefined && (
        <>
          <CardAlert>{failure.message}</CardAlert>
          {retryText !== null && (
            <Button onClick={() => commands.retryTalk(retryText)} size="sm" tone="secondary">
              Try again
            </Button>
          )}
        </>
      )}
      <AnswerControls
        hint="Tap Send when you are done talking"
        isDisabled={isSending || isFinishing}
        startLabel="Answer"
        stopLabel="Send"
        untilStopped={false}
      />
      <CardActions>
        <Button
          className="flex-1"
          onClick={commands.finishTalk}
          pending={isFinishing}
          tone="secondary"
        >
          Finish
        </Button>
      </CardActions>
      <CardNote>Your answers get the usual Debrief after you finish.</CardNote>
    </>
  );
}

function FinishedTalk({ sessionId }: { sessionId: number }) {
  const commands = usePanelCommands();
  return (
    <>
      <CardNote>That counts toward Memory and Progress like any practice.</CardNote>
      <CardActions>
        <Button
          className="flex-1"
          onClick={() => commands.openApp(debriefPath(sessionId))}
          tone="primary"
        >
          See the Debrief
        </Button>
        <Button className="flex-1" onClick={commands.home} tone="secondary">
          Done
        </Button>
      </CardActions>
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
        <CardNote>You're in a conversation in the app. Finish it there first.</CardNote>
        <CardActions>
          <Button className="flex-1" onClick={() => commands.openApp()} tone="primary">
            Open app
          </Button>
        </CardActions>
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
        <CardAlert>{error}</CardAlert>
        <CardActions>
          <Button className="flex-1" onClick={commands.openTalk} tone="primary">
            Try again
          </Button>
        </CardActions>
      </>
    );
  }
  return <CardNote>Starting the conversation…</CardNote>;
}

export function TalkView() {
  useAtomMount(talkEffectsAtom);
  const clock = useAtomValue(talkClockAtom);
  return (
    <CardFrame kind="Small talk" timer={clock?.label ?? null}>
      <TalkBody />
    </CardFrame>
  );
}
