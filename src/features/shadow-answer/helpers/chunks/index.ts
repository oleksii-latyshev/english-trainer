const MIN_WORDS = 3;
const MAX_WORDS = 8;
const CLAUSE_END = /[,;:.!?)—]$/;
const CLAUSE_STARTS = new Set([
  'and',
  'but',
  'so',
  'or',
  'because',
  'which',
  'who',
  'where',
  'when',
  'while',
  'although',
  'though',
  'since',
  'until',
  'if',
]);

function clauses(words: readonly string[]): string[][] {
  const result: string[][] = [];
  let current: string[] = [];
  for (const word of words) {
    const startsClause = CLAUSE_STARTS.has(word.toLowerCase().replace(/[^a-z]/g, ''));
    if (startsClause && current.length > 0) {
      result.push(current);
      current = [];
    }
    current.push(word);
    if (CLAUSE_END.test(word)) {
      result.push(current);
      current = [];
    }
  }
  if (current.length > 0) result.push(current);
  return result;
}

function evenlySplit(part: readonly string[]): string[][] {
  const pieces = Math.ceil(part.length / MAX_WORDS);
  const size = Math.floor(part.length / pieces);
  const longer = part.length % pieces;
  const result: string[][] = [];
  let start = 0;
  for (let piece = 0; piece < pieces; piece += 1) {
    const end = start + size + (piece < longer ? 1 : 0);
    result.push(part.slice(start, end));
    start = end;
  }
  return result;
}

function isShort(part: readonly string[]): boolean {
  return part.length < MIN_WORDS;
}

function joinsPrevious(
  short: readonly string[],
  previous: readonly string[] | undefined,
  next: readonly string[] | undefined,
): boolean {
  if (previous === undefined) return false;
  if (next === undefined) return true;
  if (previous.length + short.length <= MAX_WORDS) return true;
  if (next.length + short.length <= MAX_WORDS) return false;
  return previous.length <= next.length;
}

function withoutShortParts(parts: readonly string[][]): string[][] {
  const result = [...parts];
  let index = result.findIndex(isShort);
  while (index !== -1 && result.length > 1) {
    const short = result[index] ?? [];
    const previous = result[index - 1];
    const next = result[index + 1];
    const intoPrevious = joinsPrevious(short, previous, next);
    const merged = intoPrevious ? [...(previous ?? []), ...short] : [...short, ...(next ?? [])];
    result.splice(intoPrevious ? index - 1 : index, 2, ...evenlySplit(merged));
    index = result.findIndex(isShort);
  }
  return result;
}

export function shadowChunks(text: string): readonly string[] {
  const words = text.split(/\s+/).filter((word) => word !== '');
  return withoutShortParts(clauses(words).flatMap(evenlySplit)).map((chunk) => chunk.join(' '));
}
