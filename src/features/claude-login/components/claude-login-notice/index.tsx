import { useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useEffect, useState } from 'react';
import { Button } from '@/shared/ui/button';
import { Notice } from '@/shared/ui/notice';
import { loginNoticeCopy } from '../../helpers/login-notice-copy';
import { claudeLoginAtom } from '../../model/atoms';

function CommandRow({ command }: { command: string }) {
  const [copied, setCopied] = useState(false);
  function copy() {
    void navigator.clipboard.writeText(command).then(
      () => setCopied(true),
      () => setCopied(false),
    );
  }
  return (
    <div className="flex items-center justify-between gap-3">
      <code className="text-foreground font-mono break-all">{command}</code>
      <Button onClick={copy} size="sm" tone="secondary">
        {copied ? 'Copied' : 'Copy'}
      </Button>
    </div>
  );
}

function useRecheckOnFocus(recheck: () => void) {
  useEffect(() => {
    window.addEventListener('focus', recheck);
    return () => window.removeEventListener('focus', recheck);
  }, [recheck]);
}

export function ClaudeLoginNotice({ className }: { className?: string }) {
  const result = useAtomValue(claudeLoginAtom);
  const recheck = useAtomRefresh(claudeLoginAtom);
  useRecheckOnFocus(recheck);
  const login = Option.getOrNull(AsyncResult.value(result));
  const copy = login ? loginNoticeCopy(login) : null;
  if (!copy) return null;
  return (
    <Notice
      className={`rounded-control flex w-full flex-col gap-3 border ${className ?? ''}`}
      role="status"
      tone={copy.tone}
    >
      <p className="m-0 font-semibold">{copy.message}</p>
      <p className="m-0">{copy.steps}</p>
      <div className="flex flex-col gap-2">
        {copy.commands.map((command) => (
          <CommandRow command={command} key={command} />
        ))}
      </div>
      <div>
        <Button
          onClick={recheck}
          pending={AsyncResult.isWaiting(result)}
          size="sm"
          tone="secondary"
        >
          Check again
        </Button>
      </div>
    </Notice>
  );
}
