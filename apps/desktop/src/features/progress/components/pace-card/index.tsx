import { useAtomSet, useAtomValue } from '@effect/atom-react';
import { AsyncResult } from 'effect/reactivity';
import { shortDate } from '@/shared/helpers/short-date';
import { Button } from '@/shared/ui/button';
import { GlassPanel } from '@/shared/ui/glass-panel';
import { SegmentedControl } from '@/shared/ui/segmented-control';
import { Sparkline } from '@/shared/ui/sparkline';
import { paceTargetOptions, paceVerdict } from '../../helpers/pace-copy';
import { setPaceTargetAtom } from '../../model/atoms';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

type Props = { progress: ProgressSnapshot; onOpenRetell: () => void };

function Figure({ value }: { value: number }) {
  return (
    <div className="flex items-baseline gap-1.5">
      <span className="text-2xl font-bold tracking-tight">{value}</span>
      <span className="text-muted">words per minute</span>
    </div>
  );
}

function ByConversation({ pace }: { pace: ProgressSnapshot['pace'] }) {
  const latest = pace.conversations[pace.conversations.length - 1];
  if (latest === undefined) return null;
  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex flex-wrap items-baseline gap-x-2">
        <h3 className="text-caption text-faint font-semibold">By conversation</h3>
        <span className="text-caption text-faint ml-auto">Latest {shortDate(latest.date)}</span>
      </div>
      <Figure value={latest.words_per_minute} />
      <Sparkline
        label="Words per minute, conversation by conversation"
        values={pace.conversations.map((conversation) => conversation.words_per_minute)}
      />
    </div>
  );
}

export function PaceCard({ progress, onOpenRetell }: Props) {
  const { pace, week_starts: weekStarts } = progress;
  const setTarget = useAtomSet(setPaceTargetAtom);
  const saving = useAtomValue(setPaceTargetAtom);
  return (
    <GlassPanel aria-label="Speaking pace" className="flex flex-col gap-4 p-5">
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="text-body font-bold">Speaking pace</h2>
        <div className="ml-auto flex items-center gap-2">
          <span className="text-caption text-faint font-semibold">Target</span>
          <SegmentedControl
            label="Pace target in words per minute"
            onChange={setTarget}
            options={paceTargetOptions(pace.target)}
            size="sm"
            value={pace.target}
          />
        </div>
      </div>
      {AsyncResult.isFailure(saving) && (
        <p className="text-warn m-0" role="alert">
          Could not save your pace target. Please try again.
        </p>
      )}
      {pace.recent === null ? (
        <span className="text-muted">{paceVerdict(pace)}</span>
      ) : (
        <>
          <div className="max-narrow:grid-cols-1 grid grid-cols-3 gap-6">
            <div className="flex flex-col gap-1.5">
              <h3 className="text-caption text-faint font-semibold">Recent pace</h3>
              <Figure value={pace.recent} />
              <span className="text-caption text-muted">
                Median of your last 5 conversations · target {pace.target}
              </span>
            </div>
            <TrendBlock
              name="Words per minute, week by week"
              series={pace.per_week}
              unit="words per minute"
              weekStarts={weekStarts}
            />
            <ByConversation pace={pace} />
          </div>
          {pace.is_below_target ? (
            <div className="rounded-control border-quiet-line bg-quiet flex flex-wrap items-center gap-4 border p-4">
              <div className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="font-bold">{paceVerdict(pace)}</span>
                <span className="text-muted">
                  Retell 4/3/2: tell one story three times, in 4, then 3, then 2 minutes. The
                  shrinking time pushes your pace up.
                </span>
              </div>
              <Button onClick={onOpenRetell} tone="primary">
                Try Retell 4/3/2
              </Button>
            </div>
          ) : (
            <span className="text-ok font-semibold">{paceVerdict(pace)}</span>
          )}
        </>
      )}
    </GlassPanel>
  );
}
