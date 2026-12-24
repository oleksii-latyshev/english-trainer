import type { FormEvent, KeyboardEvent } from 'react';
import { Button } from '@/shared/ui/button';
import { Input } from '@/shared/ui/input';
import { Notice } from '@/shared/ui/notice';
import { MAX_WORD_CHARS } from '../../helpers/word-request';
import { useWordHelp } from '../../model/use-word-help';

function focusField(node: HTMLInputElement | null) {
  node?.focus();
}

export function WordForm() {
  const { state, draft, setDraft, close, ask } = useWordHelp();
  if (state.tag === 'closed') return null;
  const isLoading = state.tag === 'loading';

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    ask();
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    close();
  }

  return (
    <form
      aria-label="Type a word"
      className="rounded-card border-accent-line bg-panel shadow-overlay flex w-full max-w-155 flex-col gap-2.5 border p-4"
      onKeyDown={handleKeyDown}
      onSubmit={handleSubmit}
    >
      <label className="text-caption text-muted" htmlFor="word-help">
        Forgot a word? Type it in your own language.
      </label>
      <div className="flex gap-2">
        <Input
          autoComplete="off"
          className="h-13 w-auto min-w-0 flex-1 font-sans text-lg"
          id="word-help"
          maxLength={MAX_WORD_CHARS}
          onChange={(event) => setDraft(event.target.value)}
          ref={focusField}
          value={draft}
        />
        <Button
          disabled={draft.trim() === ''}
          pending={isLoading}
          size="lg"
          tone="primary"
          type="submit"
        >
          {isLoading ? 'Asking…' : 'Ask Eva'}
        </Button>
      </div>
      {state.tag === 'failed' && (
        <Notice
          className="rounded-control flex items-center justify-between gap-3 border"
          role="alert"
          tone="warn"
        >
          <span>{state.message}</span>
          <Button onClick={ask} size="sm" tone="secondary">
            Retry
          </Button>
        </Notice>
      )}
    </form>
  );
}
