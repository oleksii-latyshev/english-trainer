import { useAtomMount, useAtomValue } from '@effect/atom-react';
import {
  cardAtom,
  cardKeyboardAtom,
  cardOffersAtom,
  foldWatcherAtom,
  offerTimerAtom,
} from '../../model/card';
import { FoldedPill } from './folded-pill';
import { SayItCard } from './say-it-card';
import { SelfTalkCard } from './self-talk-card';

export function CheckInCard() {
  useAtomMount(cardOffersAtom);
  useAtomMount(offerTimerAtom);
  useAtomMount(foldWatcherAtom);
  useAtomMount(cardKeyboardAtom);
  const card = useAtomValue(cardAtom);
  switch (card.tag) {
    case 'hidden':
      return null;
    case 'folded':
      return <FoldedPill card={card} />;
    case 'open':
      return card.kind === 'self_talk' ? <SelfTalkCard /> : <SayItCard />;
  }
}
