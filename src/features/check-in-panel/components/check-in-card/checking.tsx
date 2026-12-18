import { MarkedTarget } from '@/shared/ui/marked-target';
import { splitTarget } from '../../helpers/target-split';

type Props = { answer: string; target: string };

export function Checking({ answer, target }: Props) {
  return (
    <div className="flex flex-col gap-3" role="status">
      <p className="text-cue leading-copy m-0 line-clamp-3 font-semibold wrap-anywhere">
        <MarkedTarget {...splitTarget(answer, target)} />
      </p>
      <span className="sr-only">Checking…</span>
      <div aria-hidden="true" className="flex flex-col gap-2">
        <span className="bg-quiet-line h-2 w-full animate-pulse rounded-full motion-reduce:animate-none" />
        <span className="bg-quiet-line h-2 w-2/3 animate-pulse rounded-full motion-reduce:animate-none" />
      </div>
    </div>
  );
}
