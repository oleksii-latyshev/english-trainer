import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { type FormEvent, useState } from 'react';
import type { SayItCheck, SayItPrompt } from '@/core/check-in';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { InfoCard } from '@/shared/ui/info-card';
import { Input } from '@/shared/ui/input';
import { Notice } from '@/shared/ui/notice';
import { sayItStateAtom, sayItWatcherAtom } from '../../model/say-it';
import { usePanelCommands } from '../../model/use-panel';
import { AnswerMic } from '../answer-mic';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

function Task({ prompt }: { prompt: SayItPrompt }) {
  return (
    <>
      <p className="m-0 text-xl leading-snug font-bold">{prompt.cue}</p>
      <p className="text-muted m-0 text-sm">
        {prompt.target_kind === 'phrase'
          ? 'Say it in English with '
          : 'Say it in English and use the rule '}
        <strong className="text-accent-text font-semibold">{prompt.target}</strong>
      </p>
    </>
  );
}

function TypedAnswer() {
  const commands = usePanelCommands();
  const [draft, setDraft] = useState('');
  function submit(event: FormEvent) {
    event.preventDefault();
    if (draft.trim() !== '') commands.submitSayItTyped(draft.trim());
  }
  return (
    <form className="flex items-center gap-2" onSubmit={submit}>
      <Input
        aria-label="Type your sentence"
        autoComplete="off"
        onChange={(event) => setDraft(event.target.value)}
        placeholder="Or type it"
        value={draft}
      />
      <Button disabled={draft.trim() === ''} size="sm" tone="secondary" type="submit">
        Check
      </Button>
    </form>
  );
}

function Result({ check }: { check: SayItCheck }) {
  const commands = usePanelCommands();
  return (
    <>
      <div className="flex items-center gap-2">
        <Chip size="md" tone={check.passed ? 'success' : 'neutral'}>
          {check.passed ? 'Nice' : 'Not quite'}
        </Chip>
        {check.counted && (
          <span className="text-faint text-xs">Counted as a review in Memory.</span>
        )}
      </div>
      <InfoCard label="You said">
        <p className="text-body m-0">“{check.answer}”</p>
      </InfoCard>
      <InfoCard label="Natural" tone="accent">
        <p className="text-body m-0">{check.natural}</p>
      </InfoCard>
      {check.why !== null && (
        <InfoCard label="Why">
          <p className="text-body m-0">{check.why}</p>
        </InfoCard>
      )}
      <div className="flex gap-2">
        <Button className="flex-1" onClick={commands.openSayIt} tone="primary">
          Another one
        </Button>
        <Button className="flex-1" onClick={commands.home} tone="secondary">
          Done
        </Button>
      </div>
    </>
  );
}

function Body() {
  const commands = usePanelCommands();
  const state = useAtomValue(sayItStateAtom);
  switch (state.tag) {
    case 'loading':
      return (
        <Notice role="status" tone="quiet">
          Writing a sentence about your work…
        </Notice>
      );
    case 'none':
      return (
        <>
          <Notice role="status" tone="plain">
            Nothing to practise yet. Set your native language in Settings and save a few phrases.
          </Notice>
          <Button onClick={commands.home} tone="secondary">
            Back to check-ins
          </Button>
        </>
      );
    case 'failed':
      return (
        <>
          <Notice role="alert" tone="warn">
            {state.message}
          </Notice>
          <Button onClick={commands.openSayIt} tone="secondary">
            Try again
          </Button>
        </>
      );
    case 'asking':
      return (
        <>
          <Task prompt={state.prompt} />
          {state.error !== '' && (
            <Notice role="alert" tone="warn">
              {state.error}
            </Notice>
          )}
          <AnswerMic hint="Tap the mic, say it, tap again" untilStopped />
          <TypedAnswer key={state.prompt.id} />
        </>
      );
    case 'checking':
      return (
        <>
          <Task prompt={state.prompt} />
          <Notice role="status" tone="quiet">
            Checking…
          </Notice>
        </>
      );
    case 'done':
      return (
        <>
          <Task prompt={state.prompt} />
          <Result check={state.check} />
        </>
      );
  }
}

export function SayItView() {
  useAtomMount(sayItWatcherAtom);
  return (
    <PanelFrame subtitle="A sentence about your work" title="Say it in English">
      <Body />
      <PanelFooter />
    </PanelFrame>
  );
}
