type Line = {
  label: string;
  sentence: string;
};

type Props = {
  lines: readonly Line[];
};

const TONES = ['text-ok', 'text-danger-text'] as const;

export function ContrastPair({ lines }: Props) {
  if (lines.length === 0) return null;
  return (
    <ul className="text-caption m-0 flex list-none flex-col gap-0.5 p-0" data-word-lookup>
      {lines.map((line, index) => (
        <li className="flex items-baseline gap-2" key={line.label}>
          <span className={`${TONES[index % TONES.length]} min-w-8 font-semibold`}>
            {line.label}
          </span>
          <span className="text-foreground">{line.sentence}</span>
        </li>
      ))}
    </ul>
  );
}
