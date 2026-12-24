import { tv } from '@/shared/ui/tv';

export const memoryRow = tv({
  slots: {
    item: 'border-line-soft border-b last:border-b-0',
    toggle:
      'hover:bg-quiet focus-visible:ring-accent max-narrow:grid-cols-[minmax(0,1fr)_2rem] grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_10rem_7.5rem_7.5rem_2rem] items-center gap-3 px-5 py-3 text-left transition-colors outline-none focus-visible:ring-2 focus-visible:ring-inset',
    cell: 'max-narrow:hidden',
    chevron: 'text-faint size-4 transition-transform duration-150 motion-reduce:transition-none',
  },
  variants: {
    isOpen: {
      true: { item: 'bg-quiet', chevron: 'rotate-180' },
      false: {},
    },
  },
});
