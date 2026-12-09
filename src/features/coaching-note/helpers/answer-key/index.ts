import type { AnswerTarget } from '../../types';

export function answerKey(target: AnswerTarget): string {
  return `${target.sessionId}:${target.sequence}`;
}

export function targetOfKey(key: string): AnswerTarget {
  const [sessionId = '', sequence = ''] = key.split(':');
  return { sessionId: Number(sessionId), sequence: Number(sequence) };
}
