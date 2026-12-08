import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { checkInOverviewAtom } from '@/core/check-in';
import { Button } from '@/shared/ui/button';
import { InfoCard } from '@/shared/ui/info-card';
import { Notice } from '@/shared/ui/notice';
import { usePanelCommands } from '../../model/use-panel';
import { PanelFrame } from '../panel-frame';
import { PanelFooter } from '../panel-frame/footer';

export function FocusView() {
  const commands = usePanelCommands();
  const focus = Option.getOrNull(AsyncResult.value(useAtomValue(checkInOverviewAtom)))?.focus;
  return (
    <PanelFrame subtitle="The rule you are working on" title="Your focus">
      {focus === undefined || focus === null ? (
        <Notice role="status" tone="quiet">
          No focus rule right now.
        </Notice>
      ) : (
        <>
          <InfoCard label="Practising" tone="warn">
            <p className="m-0 text-lg font-bold">{focus.title}</p>
            <p className="text-body m-0">{focus.summary}</p>
          </InfoCard>
          <Button onClick={commands.openFocusTalk} tone="primary">
            Talk for 2 minutes
          </Button>
        </>
      )}
      <PanelFooter />
    </PanelFrame>
  );
}
