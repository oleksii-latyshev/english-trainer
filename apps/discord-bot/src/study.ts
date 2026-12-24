import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Choice, Material, Word } from './material.ts';
import { DATA } from './memory.ts';

export type Item = {
  id: number;
  step: number;
  due: string;
  content: { type: 'word'; word: Word } | { type: 'choice'; choice: Choice };
};
type WrittenMistake = { said: string; better: string };
type State = {
  nextId: number;
  items: Item[];
  queue: number[];
  homework: string;
  written: WrittenMistake[];
  channelId: string;
  lastDaily: string;
};

const FILE = join(DATA, 'study.json');
const LADDER_DAYS = [1, 3, 7, 14, 30];
const DAILY_ITEMS = 6;
const EMPTY: State = {
  nextId: 1,
  items: [],
  queue: [],
  homework: '',
  written: [],
  channelId: '',
  lastDaily: '',
};

export function dayAfter(days: number, from = new Date()): string {
  const day = new Date(from.getFullYear(), from.getMonth(), from.getDate() + days, 12);
  return `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, '0')}-${String(day.getDate()).padStart(2, '0')}`;
}

export function loadStudy(): State {
  try {
    return { ...EMPTY, ...JSON.parse(readFileSync(FILE, 'utf8')) };
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return { ...EMPTY };
  }
}

export function changeStudy(change: Partial<State>) {
  mkdirSync(DATA, { recursive: true });
  writeFileSync(FILE, JSON.stringify({ ...loadStudy(), ...change }, null, 2));
}

function nameOf({ content }: Pick<Item, 'content'>): string {
  return (content.type === 'word' ? content.word.word : content.choice.question).toLowerCase();
}

export function addItems(contents: Item['content'][]): number[] {
  const { items, nextId } = loadStudy();
  const added: Item[] = [];
  const ids = contents.map((content) => {
    const known = [...items, ...added].find(
      (item) =>
        item.content.type === content.type &&
        nameOf(item) === nameOf({ content }) &&
        (content.type === 'word' || JSON.stringify(item.content) === JSON.stringify(content)),
    );
    if (known) return known.id;
    const item = { id: nextId + added.length, step: 0, due: dayAfter(0), content };
    added.push(item);
    return item.id;
  });
  changeStudy({ items: [...items, ...added], nextId: nextId + added.length });
  return ids;
}

export function startMaterial(material: Material) {
  const ids = addItems([
    ...material.words.map((word) => ({ type: 'word' as const, word })),
    ...material.choices.map((choice) => ({ type: 'choice' as const, choice })),
  ]);
  changeStudy({ queue: ids, ...(material.homework ? { homework: material.homework } : {}) });
}

export function startDue(): number {
  const today = dayAfter(0);
  const queue = loadStudy()
    .items.filter((item) => item.due <= today)
    .sort((a, b) => a.due.localeCompare(b.due))
    .slice(0, DAILY_ITEMS)
    .map((item) => item.id);
  changeStudy({ queue });
  return queue.length;
}

export function findItem(id: number): Item | undefined {
  return loadStudy().items.find((item) => item.id === id);
}

export function findWord(text: string): Word | undefined {
  const name = text.trim().toLowerCase();
  return loadStudy()
    .items.flatMap(({ content }) => (content.type === 'word' ? [content.word] : []))
    .find(({ word, translation }) => [word, translation].some((it) => it.toLowerCase() === name));
}

export function nextItem(): Item | undefined {
  const { queue } = loadStudy();
  return queue[0] === undefined ? undefined : findItem(queue[0]);
}

export function settle(id: number, isRight: boolean): string | undefined {
  const { items, queue } = loadStudy();
  const item = items.find((other) => other.id === id);
  if (!item || !queue.includes(id)) return undefined;
  const days = isRight ? (LADDER_DAYS[Math.min(item.step, LADDER_DAYS.length - 1)] ?? 1) : 1;
  const due = dayAfter(days);
  changeStudy({
    items: items.map((other) =>
      other.id === id ? { ...other, due, step: isRight ? other.step + 1 : 0 } : other,
    ),
    queue: queue.filter((other) => other !== id),
  });
  return days === 1 ? 'tomorrow' : `in ${days} days`;
}

export function rememberWriting(mistakes: WrittenMistake[]) {
  const { written } = loadStudy();
  changeStudy({ written: [...written, ...mistakes].slice(-8) });
}

export function practiceForTalk() {
  const { items, written } = loadStudy();
  const words = items
    .toSorted((a, b) => a.due.localeCompare(b.due))
    .flatMap(({ content }) => (content.type === 'word' ? [content.word.word] : []));
  return { wordsToUse: words.slice(0, 6), writtenMistakes: written };
}
