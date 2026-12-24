import { tv } from '@/shared/ui/tv';

export const formRow = tv({
  slots: {
    root: 'border-line-soft flex flex-wrap items-center gap-x-4 gap-y-2.5 border-t px-5 py-3 first:border-t-0',
    copy: 'min-w-0 flex-[1_1_14rem]',
    title: 'text-control block font-semibold',
    description: 'text-muted leading-copy mt-0.75 block text-xs',
    control: 'ml-auto flex max-w-full min-w-0 flex-none items-center gap-2',
  },
});
