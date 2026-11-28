import { Check, X } from 'lucide-react';

type PhraseCheck = {
  readonly phrase: string;
  readonly said: boolean;
};

type Props = {
  label: string;
  checks: readonly PhraseCheck[];
};

export function PhraseChecks({ label, checks }: Props) {
  if (checks.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <span className="text-caption text-faint">{label}</span>
      <ul className="m-0 flex list-none flex-col gap-1 p-0">
        {checks.map((check) => (
          <li
            className={`text-caption inline-flex items-center gap-1.5 ${check.said ? 'text-ok' : 'text-muted'}`}
            key={check.phrase}
          >
            {check.said ? (
              <Check aria-hidden="true" className="size-3.5" />
            ) : (
              <X aria-hidden="true" className="size-3.5" />
            )}
            <span>{check.phrase}</span>
            <span className="sr-only">{check.said ? ' said' : ' not said yet'}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
