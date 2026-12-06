import { tv } from '@/shared/ui/tv';

export const infoCard = tv({
  slots: {
    root: 'flex flex-col gap-1 rounded-2xl border px-4 py-3',
    label: 'text-xs font-semibold tracking-wide',
  },
  variants: {
    tone: {
      neutral: { root: 'border-line bg-surface', label: 'text-faint' },
      accent: { root: 'border-accent-line bg-accent-soft', label: 'text-accent-text' },
      warn: { root: 'border-warn-line bg-warn-soft', label: 'text-warn-text' },
      ok: { root: 'border-ok-line bg-ok-soft', label: 'text-ok-text' },
    },
  },
  defaultVariants: { tone: 'neutral' },
});
