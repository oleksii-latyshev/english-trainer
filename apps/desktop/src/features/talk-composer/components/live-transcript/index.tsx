import { useAtomValue } from '@effect/atom-react';
import { LiveTranscript as LiveTranscriptBubble } from '@/shared/ui/live-transcript';
import { isAudioStageAtom, liveTextAtom } from '../../model/view-atoms';

export function LiveTranscript() {
  const text = useAtomValue(liveTextAtom);
  const isAudioStage = useAtomValue(isAudioStageAtom);
  if (!isAudioStage) return null;
  return <LiveTranscriptBubble className="w-4/5 self-end" text={text} />;
}
