import { ChevronRight } from 'lucide-react';
import type { WorkKind } from '@/core/ipc';
import { IconTile } from '@/shared/ui/icon-tile';
import { ListActionRow, ListFootnote, ListGroup, ListRowText } from '@/shared/ui/list-group';
import { KINDS } from '../../helpers/kinds';

type Props = { onPick: (kind: WorkKind) => void; isDisabled: boolean };

export function KindPicker({ onPick, isDisabled }: Props) {
  return (
    <div className="flex w-full max-w-xl flex-col gap-2">
      <ListGroup>
        {KINDS.map((entry) => (
          <ListActionRow disabled={isDisabled} key={entry.kind} onClick={() => onPick(entry.kind)}>
            <span className="text-foreground flex min-w-0 flex-1 items-center gap-3">
              <IconTile tone={entry.tone}>
                <entry.icon size={16} strokeWidth={1.8} />
              </IconTile>
              <ListRowText fill subtitle={entry.line} title={entry.name} />
            </span>
            <ChevronRight aria-hidden="true" className="text-faint size-4 flex-none" />
          </ListActionRow>
        ))}
      </ListGroup>
      <ListFootnote>
        Situations come from your role and stack in Settings › About you. Nothing is sent to Slack
        or GitHub.
      </ListFootnote>
    </div>
  );
}
