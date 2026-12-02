import { useAtomRefresh, useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import { useEffect, useRef } from 'react';
import { progressAtom, progressHighlights } from '@/features/progress';
import { RecentDaysGrid, recentActivity, speakingActivityAtom } from '@/features/speaking-activity';
import { Button } from '@/shared/ui/button';

type Props = {
  currentPath: string;
  disabled: boolean;
  onOpen: () => void;
};

function useRefreshOnNavigation(currentPath: string) {
  const refreshActivity = useAtomRefresh(speakingActivityAtom);
  const refreshProgress = useAtomRefresh(progressAtom);
  const previousPath = useRef(currentPath);
  useEffect(() => {
    if (previousPath.current === currentPath) return;
    previousPath.current = currentPath;
    refreshActivity();
    refreshProgress();
  }, [currentPath, refreshActivity, refreshProgress]);
}

export function ProgressBlock({ currentPath, disabled, onOpen }: Props) {
  useRefreshOnNavigation(currentPath);
  const activity = Option.getOrNull(AsyncResult.value(useAtomValue(speakingActivityAtom)));
  const progress = Option.getOrNull(AsyncResult.value(useAtomValue(progressAtom)));
  if (activity === null) return null;
  const recent = recentActivity(activity.days, new Date());
  const highlights = progress && progressHighlights(progress);

  return (
    <section
      aria-label="Last 30 days"
      className="border-line-soft bg-quiet max-rail:hidden squat:hidden flex flex-col gap-2.5 rounded-2xl border p-3"
    >
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-caption text-quiet-foreground m-0 font-semibold">Last 30 days</h2>
        <Button className="text-caption h-6 px-2" disabled={disabled} onClick={onOpen} tone="ghost">
          Progress →
        </Button>
      </div>
      <RecentDaysGrid days={recent.days} />
      <ul className="text-faint m-0 flex list-none flex-col gap-1 p-0 text-xs leading-snug">
        <li>
          Spoken this week · <b className="text-quiet-foreground">{recent.thisWeekMinutes} min</b>
        </li>
        {highlights?.mistakeRate && (
          <li>
            Mistakes per 100 words ·{' '}
            <b className={highlights.mistakeRate.fell ? 'text-ok-text' : 'text-quiet-foreground'}>
              {highlights.mistakeRate.label}
            </b>
          </li>
        )}
        {highlights && (
          <li>
            Words used on your own · <b className="text-quiet-foreground">{highlights.ownWords}</b>
          </li>
        )}
      </ul>
    </section>
  );
}
