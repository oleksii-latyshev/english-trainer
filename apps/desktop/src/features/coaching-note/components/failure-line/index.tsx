import type { FailureCopy } from '../../helpers/failure-copy';

export function FailureLine({ copy }: { copy: FailureCopy }) {
  return (
    <span>
      {copy.message}
      {copy.command && (
        <>
          {' '}
          <code className="text-foreground font-mono break-all">{copy.command}</code>
        </>
      )}
    </span>
  );
}
