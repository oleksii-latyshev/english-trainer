import { useAtomMount, useAtomSet, useAtomValue } from '@effect/atom-react';
import { X } from 'lucide-react';
import type { FormEvent, KeyboardEvent, ReactNode } from 'react';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import { Kbd } from '@/shared/ui/kbd';
import { Notice } from '@/shared/ui/notice';
import {
  captureAtom,
  captureListenerAtom,
  draftAtom,
  lookUpAtom,
  lookupAtom,
  panelActionAtom,
  saveStateAtom,
  saveWordAtom,
} from '../../model/atoms';
import type { Part } from '../../types';

const TITLE_ID = 'word-capture-title';

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-caption text-muted font-bold tracking-wide uppercase">{label}</span>
      {children}
    </div>
  );
}

function PartText<A>({
  part,
  pending,
  render,
}: {
  part: Part<A>;
  pending: string;
  render: (value: A) => ReactNode;
}) {
  switch (part.tag) {
    case 'pending':
      return (
        <p className="text-muted m-0 text-sm" role="status">
          {pending}
        </p>
      );
    case 'failed':
      return <p className="text-muted m-0 text-sm">{part.message}</p>;
    case 'ready':
      return render(part.value);
  }
}

function AccessNeeded() {
  const act = useAtomSet(panelActionAtom);
  return (
    <>
      <h1 className="m-0 text-lg font-bold" id={TITLE_ID}>
        Allow access to save words
      </h1>
      <p className="text-muted leading-copy m-0 text-sm">
        macOS asks for Accessibility access so English Trainer can read the text you selected — only
        when you press the shortcut. Nothing else is read, and nothing is kept unless you press
        Save.
      </p>
      <div className="flex gap-2">
        <Button onClick={() => act('allow-access')} size="sm" tone="primary">
          Allow access
        </Button>
        <Button onClick={() => act('hide')} size="sm" tone="quiet">
          Close
        </Button>
      </div>
    </>
  );
}

function WordForm() {
  const draft = useAtomValue(draftAtom);
  const setDraft = useAtomSet(draftAtom);
  const lookUp = useAtomSet(lookUpAtom);
  const lookup = useAtomValue(lookupAtom);

  function submit(event: FormEvent) {
    event.preventDefault();
    lookUp(draft.trim());
  }

  return (
    <form className="flex flex-col gap-1" onSubmit={submit}>
      {lookup.tag === 'empty' && (
        <h1 className="m-0 text-base font-bold" id={TITLE_ID}>
          Select a word or a short phrase first
        </h1>
      )}
      <Input
        aria-label="Word or phrase"
        onChange={(event) => setDraft(event.target.value)}
        placeholder="Or type it here"
        value={draft}
      />
      {lookup.tag === 'empty' && (
        <span className="text-caption text-muted">
          Up to 8 words in English. Enter looks it up.
        </span>
      )}
    </form>
  );
}

function SaveRow() {
  const lookup = useAtomValue(lookupAtom);
  const saveState = useAtomValue(saveStateAtom);
  const save = useAtomSet(saveWordAtom);
  const act = useAtomSet(panelActionAtom);
  if (lookup.tag !== 'looked-up') return null;
  if (saveState.tag === 'saved') {
    return (
      <div className="flex flex-col gap-2">
        <p className="text-ok m-0 text-sm font-semibold" role="status">
          {saveState.alreadySaved
            ? 'Already in Memory.'
            : 'Saved to Memory. First review tomorrow.'}
        </p>
        <div className="flex gap-2">
          <Button onClick={() => act('open-memory')} size="sm" tone="secondary">
            Open Memory
          </Button>
          <Button onClick={() => act('hide')} size="sm" tone="quiet">
            Close
          </Button>
        </div>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2">
      {saveState.tag === 'failed' && (
        <Notice role="alert" tone="error">
          {saveState.message}
        </Notice>
      )}
      <div className="flex gap-2">
        <Button
          onClick={() => save(undefined)}
          pending={saveState.tag === 'saving'}
          size="sm"
          tone="primary"
        >
          Save
        </Button>
        <Button onClick={() => act('hide')} size="sm" tone="quiet">
          Close
        </Button>
      </div>
    </div>
  );
}

function LookedUp() {
  const lookup = useAtomValue(lookupAtom);
  if (lookup.tag !== 'looked-up') return null;
  return (
    <>
      <h1 className="m-0 text-xl font-bold tracking-tight break-words" id={TITLE_ID}>
        {lookup.text}
      </h1>
      <Field label="Meaning">
        <PartText
          part={lookup.explanation}
          pending="Explaining…"
          render={(value) => <p className="leading-copy m-0 text-sm">{value.meaning}</p>}
        />
      </Field>
      <Field
        label={
          lookup.translation.tag === 'ready' ? lookup.translation.value.language : 'Translation'
        }
      >
        <PartText
          part={lookup.translation}
          pending="Translating…"
          render={(value) => <p className="m-0 text-sm">{value.text}</p>}
        />
      </Field>
      {!(lookup.explanation.tag === 'ready' && lookup.explanation.value.example === undefined) &&
        lookup.explanation.tag !== 'failed' && (
          <Field label="Example">
            <PartText
              part={lookup.explanation}
              pending="Writing an example…"
              render={(value) => (
                <p className="text-muted leading-copy m-0 text-sm">“{value.example}”</p>
              )}
            />
          </Field>
        )}
    </>
  );
}

export function WordCapturePanel() {
  useAtomMount(captureListenerAtom);
  const capture = useAtomValue(captureAtom);
  const act = useAtomSet(panelActionAtom);

  function closeOnEscape(event: KeyboardEvent) {
    if (event.key === 'Escape') act('hide');
  }

  return (
    <section
      aria-labelledby={TITLE_ID}
      className="bg-background text-foreground flex h-screen flex-col gap-3 overflow-y-auto p-4"
      onKeyDown={closeOnEscape}
    >
      <header className="flex items-center justify-between gap-2">
        <span className="text-caption text-muted font-semibold">Save to Memory</span>
        <div className="flex items-center gap-2">
          <Kbd>esc</Kbd>
          <Button aria-label="Close" iconOnly onClick={() => act('hide')} size="sm" tone="quiet">
            <X aria-hidden="true" />
          </Button>
        </div>
      </header>
      {capture?.access === 'needed' ? (
        <AccessNeeded />
      ) : (
        <>
          <WordForm />
          <LookedUp />
          <SaveRow />
        </>
      )}
    </section>
  );
}
