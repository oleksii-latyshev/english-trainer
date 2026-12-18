import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import {
  AudioLines,
  Languages,
  MessageCircle,
  Quote,
  Repeat,
  Settings,
  Target,
} from 'lucide-react';
import { checkInOverviewAtom } from '@/core/check-in';
import { dueMemory, learningMemoryAtom } from '@/core/learning-memory';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { IconTile } from '@/shared/ui/icon-tile';
import { ListFootnote, ListGroup, ListLinkRow } from '@/shared/ui/list-group';
import { Notice } from '@/shared/ui/notice';
import { CHECK_IN_SETTINGS_PATH } from '../../helpers/app-paths';
import { dueSummary } from '../../helpers/due-pick';
import { snoozeLine } from '../../helpers/snooze-line';
import { usePanelCommands } from '../../model/use-panel';
import { PanelFrame } from '../panel-frame';

export function PanelHome() {
  const commands = usePanelCommands();
  const overview = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)));
  const due = dueMemory(useAtomValue(learningMemoryAtom));
  const dueCount = due.tag === 'ready' ? due.dueCount : 0;

  return (
    <PanelFrame isHome subtitle="Pick one, or close this" title="Got a minute?">
      {overview === null ? (
        <Notice role="status" tone="quiet">
          Loading check-ins…
        </Notice>
      ) : (
        <ListGroup>
          <ListLinkRow
            icon={
              <IconTile tone="sky">
                <MessageCircle />
              </IconTile>
            }
            onClick={commands.openTalk}
            subtitle="About 2 minutes with Eva"
            title="Small talk"
          />
          <ListLinkRow
            icon={
              <IconTile tone="green">
                <Quote />
              </IconTile>
            }
            onClick={commands.openConstruction}
            subtitle={overview.construction.text}
            title="A construction"
          />
          <ListLinkRow
            icon={
              <IconTile tone="grey">
                <AudioLines />
              </IconTile>
            }
            onClick={commands.openSelfTalk}
            subtitle={overview.self_talk_question ?? "One minute on what you're doing now"}
            title="Self-talk"
          />
          <ListLinkRow
            icon={
              <IconTile tone="green">
                <Languages />
              </IconTile>
            }
            onClick={commands.openSayIt}
            subtitle="A sentence about your work, said in English"
            title="Say it in English"
          />
          {dueCount > 0 && (
            <ListLinkRow
              icon={
                <IconTile tone="red">
                  <Repeat />
                </IconTile>
              }
              onClick={commands.openDue}
              subtitle={dueSummary(dueCount)}
              title="Due today"
              trailing={<Chip tone="sky">{dueCount}</Chip>}
            />
          )}
          {overview.focus !== null && (
            <ListLinkRow
              icon={
                <IconTile tone="amber">
                  <Target />
                </IconTile>
              }
              onClick={commands.openFocus}
              subtitle={overview.focus.title}
              title="Your focus"
            />
          )}
        </ListGroup>
      )}
      <ListFootnote className="px-1">
        Check-ins count in Memory and Progress like any practice.
      </ListFootnote>
      {overview !== null && overview.snoozed_until_ms !== null && (
        <p className="text-faint m-0 px-1 text-xs">{snoozeLine(overview.snoozed_until_ms)}</p>
      )}
      <div className="mt-auto flex items-center gap-2">
        <Button className="flex-1" onClick={() => commands.openApp()} tone="primary">
          Open English Trainer
        </Button>
        <Button
          aria-label="Check-in settings"
          iconOnly
          onClick={() => commands.openApp(CHECK_IN_SETTINGS_PATH)}
          tone="secondary"
        >
          <Settings aria-hidden="true" />
        </Button>
      </div>
    </PanelFrame>
  );
}
