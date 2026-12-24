import { useAtomValue } from '@effect/atom-react';
import type { ReactNode } from 'react';
import { answerClockAtom } from '../../model/answer';
import { usePanelCommands } from '../../model/use-panel';
import { PanelFrame } from '../panel-frame';
import { CardHeader } from './card-header';

type Props = {
  kind: string;
  timer?: string | null;
  children: ReactNode;
};

export function CardFrame({ kind, timer, children }: Props) {
  const commands = usePanelCommands();
  const clock = useAtomValue(answerClockAtom);
  return (
    <PanelFrame>
      <CardHeader kind={kind} onBack={commands.home} timer={timer === undefined ? clock : timer} />
      {children}
    </PanelFrame>
  );
}
