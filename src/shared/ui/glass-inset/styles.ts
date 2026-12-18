import { tv } from '@/shared/ui/tv';

export const glassInset = tv({
  base: 'rounded-control flex flex-col gap-1 border p-3',
  variants: {
    tone: {
      neutral: 'border-quiet-line bg-quiet',
      warn: 'border-warn-line bg-warn-soft text-warn-text',
    },
  },
  defaultVariants: { tone: 'neutral' },
});
