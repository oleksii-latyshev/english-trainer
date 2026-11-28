import { GlassPanel } from '@/shared/ui/glass-panel';
import { shortDate } from '../../helpers/progress-copy';
import type { ProgressSnapshot } from '../../types';
import { TrendBlock } from '../trend-block';

export function OwnSpeechCard({ progress }: { progress: ProgressSnapshot }) {
  const { own_speech: ownSpeech, week_starts: weekStarts } = progress;
  return (
    <GlassPanel aria-label="Words in your own speech" className="flex flex-col gap-3 p-5">
      <h2 className="text-body font-bold">Words in your own speech</h2>
      <TrendBlock
        name="Saved words you used yourself"
        series={ownSpeech.per_week}
        unit="words"
        weekStarts={weekStarts}
      />
      {ownSpeech.latest.length > 0 && (
        <ul className="border-quiet-line m-0 flex list-none flex-col gap-1 border-t p-0 pt-3">
          {ownSpeech.latest.map((example) => (
            <li key={`${example.phrase}-${example.date}`}>
              Used <b>{example.phrase}</b> on {shortDate(example.date)}
            </li>
          ))}
        </ul>
      )}
    </GlassPanel>
  );
}
