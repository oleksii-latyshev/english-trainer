import { tv } from '@/shared/ui/tv';

export const markedTarget = tv({
  base: 'rounded-sm px-0.5 font-semibold',
  variants: {
    tone: {
      accent: 'bg-accent-soft text-foreground',
      ok: 'bg-ok-soft text-ok-text',
    },
  },
  defaultVariants: { tone: 'accent' },
});
