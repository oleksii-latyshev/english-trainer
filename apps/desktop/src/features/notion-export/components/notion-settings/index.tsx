import { useAtom, useAtomMount, useAtomSet, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import type { ChangeEvent, FormEvent, MouseEvent } from 'react';
import { openExternalLinkAtom } from '@/core/external-link';
import { ipcFailureMessage, type NotionStatus } from '@/core/ipc';
import { Button } from '@/shared/ui/button';
import { FormRow } from '@/shared/ui/form-row';
import { GroupCard } from '@/shared/ui/group-card';
import { Input } from '@/shared/ui/input';
import { Notice } from '@/shared/ui/notice';
import { statusText } from '../../helpers/status-text';
import {
  connectNotionAtom,
  disconnectNotionAtom,
  notionFailureAtom,
  notionIsBusyAtom,
  notionStatusAtom,
  notionSyncWatchAtom,
  notionTokenDraftAtom,
  syncNotionAtom,
} from '../../model/atoms';

const CONNECTIONS_URL = 'https://app.notion.com/developers/connections';
const FAILURE_FALLBACK = 'Could not update the Notion connection. Try again.';

function ConnectForm() {
  const [draft, setDraft] = useAtom(notionTokenDraftAtom);
  const isBusy = useAtomValue(notionIsBusyAtom);
  const connect = useAtomSet(connectNotionAtom);
  const openLink = useAtomSet(openExternalLinkAtom);

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    connect(draft);
  }

  function handleTokenInput(event: ChangeEvent<HTMLInputElement>) {
    const value = event.target.value;
    setDraft(value);
  }

  function handleLink(event: MouseEvent<HTMLAnchorElement>) {
    event.preventDefault();
    openLink(CONNECTIONS_URL);
  }

  return (
    <>
      <FormRow
        description={isBusy ? 'Checking the token…' : 'Not connected.'}
        htmlFor="notion-token"
        onSubmit={handleSubmit}
        title="Notion token"
      >
        <Input
          autoComplete="off"
          disabled={isBusy}
          id="notion-token"
          onChange={handleTokenInput}
          placeholder="Paste your token"
          spellCheck={false}
          type="password"
          value={draft}
        />
        <Button disabled={isBusy || draft.trim().length === 0} type="submit">
          Connect
        </Button>
      </FormRow>
      <Notice tone="quiet">
        <ol className="list-decimal pl-4">
          <li>
            Create a connection on{' '}
            <a
              className="text-link hover:text-link-hover"
              href={CONNECTIONS_URL}
              onClick={handleLink}
              rel="noreferrer"
              target="_blank"
            >
              Notion's connections page
            </a>
            .
          </li>
          <li>Give it access to one page called English.</li>
          <li>Paste its token here.</li>
        </ol>
      </Notice>
    </>
  );
}

function ConnectedRows({ status }: { status: NotionStatus }) {
  const isBusy = useAtomValue(notionIsBusyAtom);
  const disconnect = useAtomSet(disconnectNotionAtom);
  const syncNow = useAtomSet(syncNotionAtom);
  return (
    <>
      <FormRow description={statusText(status)} title={`Page: ${status.folder_title}`}>
        <Button disabled={isBusy || status.is_syncing} onClick={() => syncNow(undefined)}>
          Sync now
        </Button>
        <Button disabled={isBusy} onClick={() => disconnect(undefined)} tone="ghost">
          Disconnect
        </Button>
      </FormRow>
      {status.last_error !== null && (
        <Notice role="alert" tone="error">
          {status.last_error}
        </Notice>
      )}
    </>
  );
}

export function NotionSettings() {
  const result = useAtomValue(notionStatusAtom);
  const failure = useAtomValue(notionFailureAtom);
  useAtomMount(notionSyncWatchAtom);
  const status = Option.getOrNull(AsyncResult.value(result));

  return (
    <GroupCard id="notion" title="Notion">
      {status?.connected === true && <ConnectedRows status={status} />}
      {status?.connected === false && <ConnectForm />}
      {Option.isSome(failure) && (
        <Notice role="alert" tone="error">
          {ipcFailureMessage(failure.value, FAILURE_FALLBACK)}
        </Notice>
      )}
      <Notice tone="quiet">
        Connecting sends your corrected sentences and the answers they came from, phrases, talk
        summaries, role, stack and goals to Notion, never audio or full conversations; disconnecting
        leaves the Notion pages as they are.
      </Notice>
    </GroupCard>
  );
}
