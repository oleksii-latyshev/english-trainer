import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { MessageCircle, Repeat, Settings, Target, Timer } from 'lucide-react';
import { checkInOverviewAtom, type HourPhrase } from '@/core/check-in';
import { evaStageAtom } from '@/core/eva-growth';
import { dueMemory, learningMemoryAtom } from '@/core/learning-memory';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import { Eva } from '@/shared/ui/eva';
import { GlassInset } from '@/shared/ui/glass-inset';
import { MarkedTarget } from '@/shared/ui/marked-target';
import { QuietRow } from '@/shared/ui/quiet-row';
import { CHECK_IN_SETTINGS_PATH } from '../../helpers/app-paths';
import { hourLabel } from '../../helpers/clock-time';
import { dueSummary } from '../../helpers/due-pick';
import { usePanelCommands } from '../../model/use-panel';
import { CardNote } from '../check-in-card/note';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

const SELF_TALK_SUBTITLE = 'Say what you are doing';

function PhraseInset({ phrase }: { phrase: HourPhrase }) {
  return (
    <GlassInset className="gap-1.5">
      <p className="text-phrase m-0 leading-tight font-bold wrap-anywhere">{phrase.phrase}</p>
      <p className="text-control text-muted m-0">{phrase.meaning}</p>
      {phrase.example !== null && (
        <p className="text-caption text-faint leading-copy m-0">
          <MarkedTarget {...phrase.example} />
        </p>
      )}
    </GlassInset>
  );
}

function Header({ hour }: { hour: number }) {
  const commands = usePanelCommands();
  const stage = useAtomValue(evaStageAtom);
  return (
    <header className="flex items-center gap-2">
      <Eva decorative mood="happy" size={20} stage={stage} />
      <h1 className="text-muted m-0 flex-1 truncate text-xs font-semibold">{hourLabel(hour)}</h1>
      <Button
        aria-label="Check-in settings"
        iconOnly
        onClick={() => commands.openApp(CHECK_IN_SETTINGS_PATH)}
        size="sm"
        tone="quiet"
      >
        <Settings aria-hidden="true" />
      </Button>
    </header>
  );
}

export function PanelHome() {
  const commands = usePanelCommands();
  const overview = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)));
  const due = dueMemory(useAtomValue(learningMemoryAtom));
  const dueCount = due.tag === 'ready' ? due.dueCount : 0;

  if (overview === null) {
    return (
      <PanelFrame>
        <CardNote>Loading check-ins…</CardNote>
      </PanelFrame>
    );
  }
  const { phrase_of_hour: phrase } = overview;
  return (
    <PanelFrame>
      <Header hour={phrase.hour} />
      <PhraseInset phrase={phrase} />
      <Button onClick={() => commands.openSayIt(phrase.phrase)} tone="primary">
        Say it in English
      </Button>
      <nav aria-label="Check-ins" className="flex flex-col">
        {dueCount > 0 && (
          <QuietRow
            icon={<Repeat />}
            onClick={commands.openDue}
            subtitle={dueSummary(dueCount)}
            title="Due today"
            trailing={<Chip tone="sky">{dueCount}</Chip>}
          />
        )}
        {overview.focus !== null && (
          <QuietRow
            icon={<Target />}
            onClick={commands.openFocus}
            subtitle={overview.focus.title}
            title="Your focus"
          />
        )}
        <QuietRow
          icon={<Timer />}
          onClick={commands.openSelfTalk}
          subtitle={overview.self_talk_question ?? SELF_TALK_SUBTITLE}
          title="One minute about now"
        />
        <QuietRow
          icon={<MessageCircle />}
          onClick={commands.openTalk}
          subtitle="About 2 minutes with Eva"
          title="Small talk"
        />
      </nav>
      <PanelFooter status={overview.prompt_status} />
    </PanelFrame>
  );
}
