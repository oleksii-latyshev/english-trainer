import type { CardKind } from '@/core/check-in';
import type { CardLeave } from '../../types';
import { timeOfDay } from '../clock-time';

const SAY_IT_LABEL = 'Say it in English';
const FIX_IT_LABEL = 'Fix it again';
const SELF_TALK_LABEL = 'One minute about now';
const SNOOZE_MS = 60 * 60 * 1000;

type TargetKind = 'phrase' | 'rule';

export function cardKindLabel(kind: CardKind, targetKind: TargetKind | null): string {
  if (kind === 'self_talk') return SELF_TALK_LABEL;
  return targetKind === 'rule' ? FIX_IT_LABEL : SAY_IT_LABEL;
}

export function busyUntilLabel(nowMs: number): string {
  return timeOfDay(nowMs + SNOOZE_MS);
}

export function foldedCopy(leave: Extract<CardLeave, 'later' | 'busy'>, until: string): string {
  return leave === 'later' ? 'Later — at your next break' : `Quiet for an hour, until ${until}`;
}
