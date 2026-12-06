import { tv } from '@/shared/ui/tv';

export const chatBubble = tv({
  base: 'text-control leading-copy max-w-[85%] rounded-2xl px-3.5 py-2 wrap-break-word',
  variants: {
    side: {
      start: 'border-line bg-surface-2 text-foreground self-start rounded-bl-md border',
      end: 'bg-accent text-on-accent self-end rounded-br-md',
    },
  },
  defaultVariants: { side: 'start' },
});
