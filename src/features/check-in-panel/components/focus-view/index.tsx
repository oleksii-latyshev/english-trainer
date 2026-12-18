import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { checkInOverviewAtom } from '@/core/check-in';
import { Button } from '@/shared/ui/button';
import { GlassInset } from '@/shared/ui/glass-inset';
import { usePanelCommands } from '../../model/use-panel';
import { CardActions } from '../check-in-card/actions';
import { CardFrame } from '../check-in-card/card-frame';
import { CardNote } from '../check-in-card/note';

export function FocusView() {
  const commands = usePanelCommands();
  const focus = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)))?.focus;
  return (
    <CardFrame kind="Your focus">
      {focus === undefined || focus === null ? (
        <CardNote>No focus rule right now.</CardNote>
      ) : (
        <>
          <GlassInset>
            <p className="text-cue m-0 font-semibold">{focus.title}</p>
            <p className="text-control text-muted m-0">{focus.summary}</p>
          </GlassInset>
          <CardActions>
            <Button className="flex-1" onClick={commands.openFocusTalk} tone="primary">
              Talk for 2 minutes
            </Button>
          </CardActions>
        </>
      )}
    </CardFrame>
  );
}
