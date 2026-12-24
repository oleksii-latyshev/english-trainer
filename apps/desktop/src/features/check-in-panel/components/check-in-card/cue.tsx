type Props = { text: string; isCompact?: boolean };

export function Cue({ text, isCompact = false }: Props) {
  return isCompact ? (
    <p className="text-caption text-muted m-0 wrap-anywhere">{text}</p>
  ) : (
    <p className="text-cue leading-copy m-0 font-semibold wrap-anywhere">{text}</p>
  );
}
