import { Check } from 'lucide-react';
import { GlassInset } from '@/shared/ui/glass-inset';
import { MarkedTarget } from '@/shared/ui/marked-target';
import { splitTarget } from '../../helpers/target-split';

type Props = {
  passed: boolean;
  target: string;
  said: string;
  natural: string;
  why: string | null;
};

export function CardResult({ passed, target, said, natural, why }: Props) {
  return (
    <div className="flex flex-col gap-3">
      <p className="text-cue m-0 flex items-center gap-2 font-semibold">
        {passed ? (
          <>
            <Check aria-hidden="true" className="text-ok-text size-5 flex-none" />
            <span>
              You used <em className="font-bold not-italic">{target}</em>
            </span>
          </>
        ) : (
          <>
            <span aria-hidden="true" className="bg-warn size-2.5 flex-none rounded-full" />
            <span>Almost — one fix</span>
          </>
        )}
      </p>
      <section aria-label="You said" className="flex flex-col gap-0.5">
        <h2 className="text-faint m-0 text-xs font-semibold">You said</h2>
        <p className="text-control text-muted m-0 wrap-anywhere">{said}</p>
      </section>
      <section aria-label="More natural" className="flex flex-col gap-0.5">
        <h2 className="text-faint m-0 text-xs font-semibold">More natural</h2>
        <p className="text-ok-text m-0 text-base font-semibold wrap-anywhere">
          <MarkedTarget {...splitTarget(natural, target)} tone="ok" />
        </p>
      </section>
      {!passed && why !== null && (
        <GlassInset>
          <p className="text-control m-0" role="note">
            {why}
          </p>
        </GlassInset>
      )}
    </div>
  );
}
