import { shortDate } from '@/shared/helpers/short-date';
import { formatRate, plural } from '../../helpers/progress-copy';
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
      {change.after ? (
        <div className="flex flex-col gap-2">
          <Quote label="Before" text={change.example.said} date={change.example.date} />
          <Quote label="After" text={change.after.said} date={change.after.date} />
        </div>
      ) : (
        <blockquote className="border-accent-line m-0 flex flex-col gap-0.5 border-l-2 pl-3">
          <span>
            <span className="text-faint">You said </span>“{change.example.said}”
          </span>
          <span>
            <span className="text-faint">More natural </span>“{change.example.more_natural}”
          </span>
          <span className="text-caption text-faint">{shortDate(change.example.date)}</span>
        </blockquote>
      )}
    </section>
  );
}

type QuoteProps = { label: string; text: string; date: string };

function Quote({ label, text, date }: QuoteProps) {
  return (
    <blockquote
      aria-label={label}
      className="border-accent-line m-0 flex flex-col gap-0.5 border-l-2 pl-3"
    >
      <span className="text-caption text-faint">
        {label} · {shortDate(date)}
      </span>
      <span>“{text}”</span>
    </blockquote>
  );
}
