export type TargetSplit = {
  readonly before: string;
  readonly mark: string;
  readonly after: string;
};

export function splitTarget(text: string, target: string): TargetSplit {
  const start = target === '' ? -1 : text.toLowerCase().indexOf(target.toLowerCase());
  if (start === -1) return { before: text, mark: '', after: '' };
  const end = start + target.length;
  return { before: text.slice(0, start), mark: text.slice(start, end), after: text.slice(end) };
}
