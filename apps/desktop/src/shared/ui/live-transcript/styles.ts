import { tv } from '@/shared/ui/tv';

export const liveTranscript = tv({
  slots: {
    base: 'flex flex-col items-end gap-2',
    bubble:
      'border-accent-line bg-surface text-body text-live-text leading-copy rounded-2xl rounded-tr-md border border-dashed px-4.5 py-3.5 wrap-anywhere',
    caret:
      'bg-accent ml-0.5 inline-block h-4 w-0.5 translate-y-0.75 animate-pulse motion-reduce:animate-none',
    caption: 'text-caption text-faint pr-1',
  },
});
