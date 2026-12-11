import { tv } from '@/shared/ui/tv';

export const countdownRing = tv({
  slots: {
    root: 'relative inline-flex size-19 shrink-0 items-center justify-center',
    svg: 'absolute inset-0 size-full -rotate-90',
    track: 'stroke-quiet-line',
    arc: 'stroke-accent transition-[stroke-dashoffset] duration-300 motion-reduce:transition-none',
    label: 'text-body font-bold tabular-nums',
  },
});
