import { useAtomMount, useAtomRefresh, useAtomSet, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { type KeyboardEvent, useState } from 'react';
import { ipcFailureMessage } from '@/core/ipc';
import {
  requestWordCaptureAccessAtom,
  type WordCaptureSettings as Settings,
  saveWordCaptureSettingsAtom,
  wordCaptureOverviewAtom,
} from '@/core/word-capture';
import { Button } from '@/shared/ui/button';
import { FormRow } from '@/shared/ui/form-row';
import { GroupCard } from '@/shared/ui/group-card';
import { Kbd } from '@/shared/ui/kbd';
import { ListFootnote } from '@/shared/ui/list-group';
import { Notice } from '@/shared/ui/notice';
import { Switch } from '@/shared/ui/switch';
import { shortcutFromKeys, shortcutLabel } from '../../helpers/shortcut';
import { refreshOnFocusAtom } from '../../model/refresh';

const SAVE_FAILED = 'The shortcut settings could not be saved. Please try again.';

function ShortcutField({
  shortcut,
  onChange,
}: {
  shortcut: string;
  onChange: (s: string) => void;
}) {
  const [isRecording, setRecording] = useState(false);

  function record(event: KeyboardEvent) {
    if (!isRecording) return;
    event.preventDefault();
    if (event.key === 'Escape') {
      setRecording(false);
      return;
    }
    const recorded = shortcutFromKeys(event.nativeEvent);
    if (recorded === undefined) return;
    setRecording(false);
    onChange(recorded);
  }

  return (
    <div className="flex items-center gap-2">
      <Kbd aria-label="Current shortcut">{shortcutLabel(shortcut)}</Kbd>
      <Button
        onBlur={() => setRecording(false)}
        onClick={() => setRecording(true)}
        onKeyDown={record}
        size="sm"
        tone="secondary"
      >
        {isRecording ? 'Press the new shortcut…' : 'Change'}
      </Button>
    </div>
  );
}

export function WordCaptureSettings() {
  useAtomMount(refreshOnFocusAtom);
  const overview = useAtomValue(wordCaptureOverviewAtom);
  const saveResult = useAtomValue(saveWordCaptureSettingsAtom);
  const save = useAtomSet(saveWordCaptureSettingsAtom);
  const requestAccess = useAtomSet(requestWordCaptureAccessAtom);
  const reload = useAtomRefresh(wordCaptureOverviewAtom);
  const current = Option.getOrNull(AsyncResult.value(overview));
  const saveFailure = AsyncResult.isWaiting(saveResult)
    ? Option.none()
    : AsyncResult.error(saveResult);

  if (current !== null && !current.supported) return null;

  function change(patch: Partial<Settings>) {
    if (current !== null) save({ ...current.settings, ...patch });
  }

  return (
    <GroupCard id="word-capture" title="Words from other apps">
      <p className="text-muted leading-copy px-4 pt-1 pb-3 text-sm">
        Select a word or phrase in any app and press the shortcut: see what it means, in your
        language, with an example, and save it to Memory for review.
      </p>
      {current === null ? (
        <FormRow
          description={
            AsyncResult.isFailure(overview)
              ? 'The shortcut settings could not be loaded.'
              : 'Loading…'
          }
          title="Words from other apps"
        >
          {AsyncResult.isFailure(overview) && <Button onClick={reload}>Retry</Button>}
        </FormRow>
      ) : (
        <>
          <FormRow
            description="Select text anywhere and press the shortcut. macOS asks for Accessibility access when you turn this on."
            title="Save words from other apps"
          >
            <Switch
              checked={current.settings.enabled}
              isLabelHidden
              label="Save words from other apps"
              onCheckedChange={(enabled) => change({ enabled })}
            />
          </FormRow>
          <FormRow title="Shortcut">
            <ShortcutField
              onChange={(shortcut) => change({ shortcut })}
              shortcut={current.settings.shortcut}
            />
          </FormRow>
          <FormRow
            description="macOS asks for it so English Trainer can read the text you selected — only when you press the shortcut."
            title="Accessibility access"
          >
            {current.access_granted ? (
              <span className="text-ok text-sm font-semibold">Allowed</span>
            ) : (
              <div className="flex items-center gap-2">
                <span className="text-warn text-sm font-semibold">Not allowed yet</span>
                <Button onClick={() => requestAccess(undefined)} size="sm" tone="secondary">
                  Allow access
                </Button>
              </div>
            )}
          </FormRow>
        </>
      )}
      {Option.isSome(saveFailure) && (
        <Notice role="alert" tone="error">
          {ipcFailureMessage(saveFailure.value, SAVE_FAILED)}
        </Notice>
      )}
      <ListFootnote className="py-3">
        Off by default. Nothing else is read, and nothing is kept unless you press Save. If an app
        does not share its selection, the text is copied for a moment and your clipboard is put
        back.
      </ListFootnote>
    </GroupCard>
  );
}
