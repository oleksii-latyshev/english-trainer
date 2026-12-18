import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { useCallback, useContext } from 'react';
import { cardKindLabel } from '../../helpers/card-copy';
import { answerClockAtom } from '../../model/answer';
import { cardTypingAtom, leaveCard } from '../../model/card';
import { sayItStateAtom, sayItWatcherAtom, startSayIt } from '../../model/say-it';
import { SayItBody } from '../say-it-view';
import { CardShell } from './card-shell';

export function SayItCard() {
  const registry = useContext(RegistryContext);
  useAtomMount(sayItWatcherAtom);
  const state = useAtomValue(sayItStateAtom);
  const clock = useAtomValue(answerClockAtom);
  const targetKind =
    state.tag === 'asking' || state.tag === 'checking' || state.tag === 'done'
      ? state.prompt.target_kind
      : null;
  const setTyping = useCallback(
    (isTyping: boolean) => registry.set(cardTypingAtom, isTyping),
    [registry],
  );
  return (
    <CardShell kind={cardKindLabel('construction', targetKind)} timer={clock}>
      <SayItBody
        onDone={() => leaveCard(registry, 'done')}
        onReload={() => startSayIt(registry)}
        onTypingChange={setTyping}
      />
    </CardShell>
  );
}
