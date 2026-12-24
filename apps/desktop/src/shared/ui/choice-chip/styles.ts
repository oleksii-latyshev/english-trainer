import { tv } from '@/shared/ui/tv';

export const choiceChip = tv({
  base: 'border-quiet-line bg-quiet text-control text-quiet-foreground hover:bg-surface-2 focus-visible:ring-accent focus-visible:ring-offset-background aria-pressed:border-accent-line aria-pressed:bg-accent-soft aria-pressed:text-foreground inline-flex h-8.5 cursor-pointer items-center rounded-full border px-3.5 font-semibold whitespace-nowrap transition duration-150 ease-in-out outline-none focus-visible:ring-2 focus-visible:ring-offset-2 disabled:cursor-default disabled:opacity-50 motion-reduce:transition-none',
  variants: {
    mark: {
      none: '',
      ok: 'aria-pressed:border-ok-line aria-pressed:bg-ok-bg aria-pressed:text-ok disabled:opacity-100',
      warn: 'aria-pressed:border-warn-line aria-pressed:bg-warn-soft aria-pressed:text-warn-text disabled:opacity-100',
    },
  },
  defaultVariants: { mark: 'none' },
});
