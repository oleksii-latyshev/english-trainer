import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { Keyboard, Mic } from 'lucide-react';
import { type FormEvent, useEffect, useRef, useState } from 'react';
import type { SayItCheck, SayItPrompt } from '@/core/check-in';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import { answerViewAtom } from '../../model/answer';
import { sayItStateAtom, sayItWatcherAtom } from '../../model/say-it';
import { usePanelCommands } from '../../model/use-panel';
import { CardActions } from '../check-in-card/actions';
import { AnswerControls } from '../check-in-card/answer-controls';
import { CardFrame } from '../check-in-card/card-frame';
import { Checking } from '../check-in-card/checking';
import { Cue } from '../check-in-card/cue';
import { CardAlert, CardNote } from '../check-in-card/note';
import { CardResult } from '../check-in-card/result';
import { TargetChip } from '../check-in-card/target-chip';

const KIND = 'Say it in English';

function targetLead(prompt: SayItPrompt) {
  return prompt.target_kind === 'phrase' ? 'Use' : 'Rule:';
}

type TypingChange = (isTyping: boolean) => void;

function TypedAnswer({
  onSpeak,
  onTypingChange,
}: {
  onSpeak: () => void;
  onTypingChange?: TypingChange;
}) {
  const commands = usePanelCommands();
  const [draft, setDraft] = useState('');
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    onTypingChange?.(true);
    field.current?.focus();
    return () => onTypingChange?.(false);
  }, [onTypingChange]);
  function submit(event: FormEvent) {
    event.preventDefault();
    if (draft.trim() !== '') commands.submitSayItTyped(draft.trim());
  }
  return (
    <form onSubmit={submit}>
      <CardActions>
        <Input
          aria-label="Type your sentence"
          autoComplete="off"
          className="h-10 min-w-0 flex-1"
          onChange={(event) => setDraft(event.target.value)}
          placeholder="Type it"
          ref={field}
          value={draft}
        />
        <Button disabled={draft.trim() === ''} tone="primary" type="submit">
          Check
        </Button>
        <Button aria-label="Say it instead" iconOnly onClick={onSpeak} tone="secondary">
          <Mic aria-hidden="true" />
        </Button>
      </CardActions>
    </form>
  );
}

function Asking({
  prompt,
  error,
  onTypingChange,
}: {
  prompt: SayItPrompt;
  error: string;
  onTypingChange?: TypingChange;
}) {
  const [isTyping, setIsTyping] = useState(false);
  const isRecording = useAtomValue(answerViewAtom).tag === 'recording';
  return (
    <>
      <Cue isCompact={isRecording} text={prompt.cue} />
      <div>
        <TargetChip lead={targetLead(prompt)} target={prompt.target} />
      </div>
      {error !== '' && <CardAlert>{error}</CardAlert>}
      {isTyping ? (
        <TypedAnswer
          key={prompt.id}
          onSpeak={() => setIsTyping(false)}
          onTypingChange={onTypingChange}
        />
      ) : (
        <AnswerControls
          secondary={
            <Button
              aria-label="Type instead"
              iconOnly
              onClick={() => setIsTyping(true)}
              tone="secondary"
            >
              <Keyboard aria-hidden="true" />
            </Button>
          }
          startLabel="Say it"
          stopLabel="Done"
          target={prompt.target}
          untilStopped
        />
      )}
    </>
  );
}

function Result({
  prompt,
  check,
  onDone,
}: {
  prompt: SayItPrompt;
  check: SayItCheck;
  onDone: () => void;
}) {
  const commands = usePanelCommands();
  return (
    <>
      <CardResult
        natural={check.natural}
        passed={check.passed}
        said={check.answer}
        target={prompt.target}
        why={check.why}
      />
      {check.counted && <CardNote>Counted as a review in Memory.</CardNote>}
      <CardActions>
        {!check.passed && (
          <Button className="flex-1" onClick={commands.retrySayIt} tone="primary">
            Say it again
          </Button>
        )}
        <Button className="flex-1" onClick={onDone} tone={check.passed ? 'primary' : 'secondary'}>
          Done
        </Button>
      </CardActions>
    </>
  );
}

type BodyProps = {
  onDone: () => void;
  onReload: () => void;
  onTypingChange?: TypingChange;
};

export function SayItBody({ onDone, onReload, onTypingChange }: BodyProps) {
  const state = useAtomValue(sayItStateAtom);
  switch (state.tag) {
    case 'loading':
      return <CardNote>Writing a sentence about your work…</CardNote>;
    case 'none':
      return (
        <CardNote>
          Nothing to practise yet. Set your native language in Settings and save a few phrases.
        </CardNote>
      );
    case 'failed':
      return (
        <>
          <CardAlert>{state.message}</CardAlert>
          <CardActions>
            <Button className="flex-1" onClick={onReload} tone="primary">
              Try again
            </Button>
          </CardActions>
        </>
      );
    case 'asking':
      return <Asking error={state.error} onTypingChange={onTypingChange} prompt={state.prompt} />;
    case 'checking':
      return (
        <>
          <Cue isCompact text={state.prompt.cue} />
          <div>
            <TargetChip lead={targetLead(state.prompt)} target={state.prompt.target} />
          </div>
          <Checking answer={state.answer} target={state.prompt.target} />
        </>
      );
    case 'done':
      return <Result check={state.check} onDone={onDone} prompt={state.prompt} />;
  }
}

export function SayItView() {
  const commands = usePanelCommands();
  useAtomMount(sayItWatcherAtom);
  return (
    <CardFrame kind={KIND}>
      <SayItBody onDone={commands.home} onReload={() => commands.openSayIt()} />
    </CardFrame>
  );
}
