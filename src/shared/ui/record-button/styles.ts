import { tv } from '@/shared/ui/tv';

export const recordButton = tv({
  base: 'svg:pointer-events-none svg:size-6 focus-visible:ring-accent focus-visible:ring-offset-background relative inline-flex size-14 shrink-0 cursor-pointer items-center justify-center rounded-full border transition duration-150 ease-out outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-97 disabled:pointer-events-none disabled:opacity-60 motion-reduce:transition-none',
  variants: {
    state: {
      ready:
        'border-control-line bg-surface-3 text-foreground shadow-control enabled:hover:bg-surface-3',
      live: 'bg-accent text-on-accent shadow-glow ring-accent-soft border-transparent ring-6',
      busy: 'border-control-line bg-surface-2 text-muted',
      invite:
        "bg-accent text-on-accent shadow-primary enabled:hover:bg-accent-hover before:bg-accent isolate border-transparent before:absolute before:inset-0 before:-z-10 before:animate-ping before:rounded-full before:opacity-45 before:content-[''] disabled:before:hidden motion-reduce:before:hidden motion-reduce:before:animate-none",
    },
    size: {
      md: '',
      hero: 'svg:size-9 size-24',
    },
  },
  defaultVariants: { state: 'ready', size: 'md' },
});
