import { useAtomValue } from '@effect/atom-react';
import { LiveTranscript as LiveTranscriptBubble } from '@/shared/ui/live-transcript';
import { livePreviewAtom } from '../../model/view-atoms';

export function LiveTranscript() {
  const text = useAtomValue(livePreviewAtom);
  return <LiveTranscriptBubble className="w-4/5 max-w-140 self-end" text={text} />;
}
