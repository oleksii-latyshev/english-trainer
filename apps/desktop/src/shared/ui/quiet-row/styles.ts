import { tv } from '@/shared/ui/tv';

export const quietRow = tv({
  slots: {
    root: 'hover:bg-quiet focus-visible:ring-accent rounded-control flex h-13 w-full cursor-pointer items-center gap-3 px-3 text-left outline-none focus-visible:ring-2',
    icon: 'text-muted svg:size-5 flex size-5 flex-none items-center justify-center',
    copy: 'flex min-w-0 flex-1 flex-col',
    title: 'text-control truncate font-medium',
    subtitle: 'text-faint truncate text-xs',
    trailing: 'text-muted flex flex-none items-center gap-1.5',
  },
});
