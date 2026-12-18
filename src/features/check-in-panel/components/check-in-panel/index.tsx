import { useAtomMount, useAtomValue } from '@effect/atom-react';
import { panelShownAtom, sayItRequestsAtom } from '../../model/effects';
import { panelViewAtom } from '../../model/navigation';
import { ConstructionView } from '../construction-view';
import { DueView } from '../due-view';
import { FocusView } from '../focus-view';
import { PanelHome } from '../panel-home';
import { SayItView } from '../say-it-view';
import { SelfTalkView } from '../self-talk-view';
import { TalkView } from '../talk-view';

export function CheckInPanel() {
  useAtomMount(panelShownAtom);
  useAtomMount(sayItRequestsAtom);
  const view = useAtomValue(panelViewAtom);
  switch (view) {
    case 'home':
      return <PanelHome />;
    case 'talk':
      return <TalkView />;
    case 'construction':
      return <ConstructionView />;
    case 'self-talk':
      return <SelfTalkView />;
    case 'due':
      return <DueView />;
    case 'focus':
      return <FocusView />;
    case 'say-it':
      return <SayItView />;
  }
}
