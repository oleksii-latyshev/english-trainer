import { useAtomRefresh, useAtomSet, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import {
  checkInOverviewAtom,
  type CheckInSettings as Settings,
  saveCheckInSettingsAtom,
} from '@/core/check-in';
import { ipcFailureMessage } from '@/core/ipc';
import { Button } from '@/shared/ui/button';
import { FormRow } from '@/shared/ui/form-row';
import { GroupCard } from '@/shared/ui/group-card';
import { Input } from '@/shared/ui/input';
import { ListFootnote } from '@/shared/ui/list-group';
import { Notice } from '@/shared/ui/notice';
import { SegmentedControl } from '@/shared/ui/segmented-control';
import { Switch } from '@/shared/ui/switch';
import { minutesToTime, timeToMinutes } from '../../helpers/time-field';
import { PER_DAY_OPTIONS } from './constants';

const LOAD_FAILED = 'Check-in settings could not be loaded.';
const SAVE_FAILED = 'Check-in settings could not be saved. Please try again.';

export function CheckInSettings() {
  const overview = useAtomValue(checkInOverviewAtom);
  const saveResult = useAtomValue(saveCheckInSettingsAtom);
  const save = useAtomSet(saveCheckInSettingsAtom);
  const reload = useAtomRefresh(checkInOverviewAtom);
  const settings = Option.getOrNull(AsyncResult.value(overview))?.settings ?? null;
  const saveFailure = AsyncResult.isWaiting(saveResult)
    ? Option.none()
    : AsyncResult.error(saveResult);

  function change(patch: Partial<Settings>) {
    if (settings !== null) save({ ...settings, ...patch });
  }

  function changeQuiet(key: 'quiet_from_minute' | 'quiet_to_minute', time: string) {
    const minutes = timeToMinutes(time);
    if (minutes !== undefined) change({ [key]: minutes });
  }

  return (
    <GroupCard id="check-ins" title="Check-ins">
      <p className="text-muted leading-copy px-4 pt-1 pb-3 text-sm">
        Short practice from the menu bar while you work. Eva is always one click away there; nudges
        are up to you.
      </p>
      {settings === null ? (
        <FormRow
          description={Option.match(AsyncResult.error(overview), {
            onNone: () => 'Loading check-ins…',
            onSome: (failure) => ipcFailureMessage(failure, LOAD_FAILED),
          })}
          title="Check-ins"
        >
          {AsyncResult.isFailure(overview) && <Button onClick={reload}>Retry</Button>}
        </FormRow>
      ) : (
        <>
          <FormRow description="A quiet notification when it's a good moment" title="Nudge me">
            <Switch
              checked={settings.nudges}
              isLabelHidden
              label="Nudge me"
              onCheckedChange={(nudges) => change({ nudges })}
            />
          </FormRow>
          <FormRow
            description="Instead of a notification. It never takes your keyboard until you type."
            title="Show prompts as a card at the top right"
          >
            <Switch
              checked={settings.card}
              isLabelHidden
              label="Show prompts as a card at the top right"
              onCheckedChange={(card) => change({ card })}
            />
          </FormRow>
          <FormRow
            description="Up to 3, 6 or 10 a day, at least 45 minutes apart"
            title="How often"
          >
            <SegmentedControl
              label="How often"
              onChange={(per_day) => change({ per_day })}
              options={PER_DAY_OPTIONS}
              value={settings.per_day}
            />
          </FormRow>
          <FormRow title="Quiet hours">
            <div className="flex items-center gap-2">
              <Input
                aria-label="Quiet hours from"
                className="w-28"
                defaultValue={minutesToTime(settings.quiet_from_minute)}
                onChange={(event) => changeQuiet('quiet_from_minute', event.target.value)}
                type="time"
              />
              <span aria-hidden="true" className="text-faint">
                –
              </span>
              <Input
                aria-label="Quiet hours to"
                className="w-28"
                defaultValue={minutesToTime(settings.quiet_to_minute)}
                onChange={(event) => changeQuiet('quiet_to_minute', event.target.value)}
                type="time"
              />
            </div>
          </FormRow>
          <FormRow title="Only on weekdays">
            <Switch
              checked={settings.weekdays_only}
              isLabelHidden
              label="Only on weekdays"
              onCheckedChange={(weekdays_only) => change({ weekdays_only })}
            />
          </FormRow>
          <FormRow
            description="Self-talk asks about the kind of app in front: editor, browser, chat, a call. Never its name, window or content, and nothing is saved."
            title="Ask about the app in front"
          >
            <Switch
              checked={settings.app_kind_questions}
              isLabelHidden
              label="Ask about the app in front"
              onCheckedChange={(app_kind_questions) => change({ app_kind_questions })}
            />
          </FormRow>
        </>
      )}
      {Option.isSome(saveFailure) && (
        <Notice role="alert" tone="error">
          {ipcFailureMessage(saveFailure.value, SAVE_FAILED)}
        </Notice>
      )}
      <ListFootnote className="py-3">
        Off by default. Never while a full-screen app is in front, and Focus silences them. Nothing
        to catch up on: a missed nudge simply goes away.
      </ListFootnote>
    </GroupCard>
  );
}
