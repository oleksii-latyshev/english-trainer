import { formatRate, plural, shortDate } from '../../helpers/progress-copy';
import type { ProgressSnapshot } from '../../types';

type RuleChangeData = NonNullable<ProgressSnapshot['mistakes']['improved']>;

type Props = {
  heading: string;
  change: RuleChangeData;
  weeksShown: number;
};

export function RuleChange({ heading, change, weeksShown }: Props) {
  return (
    <section aria-label={heading} className="border-quiet-line flex flex-col gap-1.5 border-t pt-3">
      <h3 className="text-caption text-faint font-semibold">{heading}</h3>
      <p className="text-body font-bold">{change.title}</p>
      <p className="text-muted">
        {formatRate(change.earlier_per_100_words)} earlier,{' '}
        {formatRate(change.recent_per_100_words)} lately, per 100 words. Seen in {change.weeks_seen}{' '}
        of {weeksShown} {plural(weeksShown, 'week', 'weeks')}.
      </p>
      <blockquote className="border-accent-line m-0 flex flex-col gap-0.5 border-l-2 pl-3">
        <span>
          <span className="text-faint">You said </span>“{change.example.said}”
        </span>
        <span>
          <span className="text-faint">More natural </span>“{change.example.more_natural}”
        </span>
        <span className="text-caption text-faint">{shortDate(change.example.date)}</span>
      </blockquote>
    </section>
  );
}
