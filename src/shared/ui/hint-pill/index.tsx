type Props = {
  label: string;
  line: string;
};

export function HintPill({ label, line }: Props) {
  return (
    <p className="border-accent-line bg-accent-soft text-caption text-foreground leading-copy m-0 w-fit max-w-full rounded-full border px-3.5 py-1.5">
      <strong className="font-semibold">{label}</strong>
      <span aria-hidden="true"> · </span>
      <span className="sr-only">: </span>
      {line}
    </p>
  );
}
