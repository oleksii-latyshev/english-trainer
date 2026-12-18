import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import { cardKindLabel } from '../../helpers/card-copy';
import { leaveCard } from '../../model/card';
import { selfTalkClockAtom, selfTalkLimitAtom, selfTalkWatcherAtom } from '../../model/self-talk';
import { SelfTalkBody, useSelfTalkQuestion } from '../self-talk-view';
import { CardShell } from './card-shell';

const FINDING_NOTE = 'Eva is picking one or two fixes. They will be saved to Mistakes.';

export function SelfTalkCard() {
  const registry = useContext(RegistryContext);
  useAtomMount(selfTalkWatcherAtom);
  useAtomMount(selfTalkLimitAtom);
  const clock = useAtomValue(selfTalkClockAtom);
  const question = useSelfTalkQuestion();
  return (
    <CardShell kind={cardKindLabel('self_talk', null)} timer={clock?.label ?? null}>
      <SelfTalkBody
        cue={question}
        findingNote={FINDING_NOTE}
        onDone={() => leaveCard(registry, 'done')}
        startLabel="Talk for a minute"
      />
    </CardShell>
  );
}
