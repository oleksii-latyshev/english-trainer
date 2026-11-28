import { tv } from '@/shared/ui/tv';

export const sparkline = tv({
  slots: {
    root: 'block h-auto w-full overflow-visible',
    line: 'stroke-accent fill-none',
    point: 'fill-accent',
    gap: 'fill-quiet-line',
  },
});
