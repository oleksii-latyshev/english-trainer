import { RegistryContext } from '@effect/atom-react';
import { useContext } from 'react';
import type { DrillNext, PhraseDrillItem, PhraseDrillView } from '@/core/phrase-drill';
import { type DrillKey, saveDrillAnswer } from '../../model/run';
import { DrillCapture } from '../drill-capture';

type Props = {
  item: PhraseDrillItem;
  runKey: DrillKey;
  view: PhraseDrillView;
  step: DrillNext;
  captureKey: string;
  isOpen: boolean;
  micBlockedReason: string | null;
};

export function SayStep({ item, runKey, view, step, captureKey, isOpen, micBlockedReason }: Props) {
  const registry = useContext(RegistryContext);
  return (
    <>
      <p className="text-muted m-0">
        Answer Eva’s question aloud. Use <b className="text-ok">{item.phrase}</b>.
      </p>
      {isOpen && (
        <DrillCapture
          blockedReason={micBlockedReason}
          target={{
            key: captureKey,
            onTranscript: (answer) =>
              saveDrillAnswer(registry, { key: runKey, view, step, answer }),
          }}
        />
      )}
    </>
  );
}
