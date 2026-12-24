import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { DATA } from './memory.ts';

const FILE = join(DATA, 'live-limit.json');
const REST_MS = 30 * 60_000;

export function isLimit(reason: string): boolean {
  return /quota|exhausted|rate.?limit|too many|\b429\b/i.test(reason);
}

export function restLive() {
  mkdirSync(DATA, { recursive: true });
  writeFileSync(FILE, JSON.stringify({ until: Date.now() + REST_MS }));
}

export function isLiveResting(): boolean {
  try {
    return JSON.parse(readFileSync(FILE, 'utf8')).until > Date.now();
  } catch {
    return false;
  }
}
