import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import type { Talk } from './talk.ts';

const HERE = import.meta.dirname;
export const DATA = process.env.FRIEND_DATA ?? join(HERE, '..', 'data');
const FACTS = join(DATA, 'facts.json');
const MAX_FACTS = 60;
const DATABASE = join(
  homedir(),
  'Library/Application Support/com.user.english-trainer/english-trainer.sqlite3',
);

export function loadFacts(): string[] {
  try {
    return JSON.parse(readFileSync(FACTS, 'utf8'));
  } catch {
    return [];
  }
}

export function saveFact(fact: string) {
  const facts = loadFacts().filter((known) => known !== fact);
  mkdirSync(DATA, { recursive: true });
  writeFileSync(FACTS, JSON.stringify([...facts, fact].slice(-MAX_FACTS), null, 2));
}

export function saveTalk(talk: Talk): string {
  mkdirSync(DATA, { recursive: true });
  const file = join(DATA, `${new Date(talk.startedAt).toISOString().replace(/[:.]/g, '-')}.json`);
  writeFileSync(file, JSON.stringify(talk, null, 2));
  return file;
}

export function loadUsualMistakes(): { said: string; better: string }[] {
  try {
    const db = new DatabaseSync(DATABASE, { readOnly: true });
    const rows = db
      .prepare(
        `SELECT original_example AS said, corrected_example AS better FROM mistakes
         WHERE status <> 'archived' ORDER BY last_seen_at DESC LIMIT 12`,
      )
      .all();
    db.close();
    return rows.map((row) => ({ said: String(row.said), better: String(row.better) }));
  } catch (error) {
    console.warn('Could not read the app database, starting without past mistakes:', String(error));
    return [];
  }
}

type Goal = { title: string; summary: string; examples: { said: string; better: string }[] };

export function loadGoals(): Goal[] {
  try {
    const db = new DatabaseSync(DATABASE, { readOnly: true });
    const examples = db.prepare(
      `SELECT original_example AS said, corrected_example AS better FROM mistakes
       WHERE rule_key = ? AND status <> 'archived' ORDER BY last_seen_at DESC LIMIT 4`,
    );
    const goals = db
      .prepare(
        `SELECT r.rule_key AS key, r.title, r.summary FROM mistakes m
         JOIN rule_cards r ON r.rule_key = m.rule_key
         WHERE m.status <> 'archived' AND r.rule_key NOT IN ('word_choice', 'collocation')
         GROUP BY r.rule_key ORDER BY COUNT(*) DESC, r.rule_key LIMIT 8`,
      )
      .all()
      .map((rule) => ({
        title: String(rule.title),
        summary: String(rule.summary),
        examples: examples
          .all(String(rule.key))
          .map((row) => ({ said: String(row.said), better: String(row.better) })),
      }));
    db.close();
    return goals;
  } catch (error) {
    console.warn('Could not read the app database, starting without goals:', String(error));
    return [];
  }
}
