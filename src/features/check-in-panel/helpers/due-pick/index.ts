import type { LearningItemRef, LearningMemory } from '@/core/learning-memory';

export function dueKey(ref: LearningItemRef): string {
  return `${ref.itemType}:${ref.itemId}`;
}

export function dueSummary(count: number): string {
  return count === 1 ? '1 phrase or mistake' : `${count} phrases and mistakes`;
}

export function nextDueItem(
  memory: LearningMemory,
  answered: readonly string[],
): LearningItemRef | undefined {
  const phrases = memory.phrase_cards
    .filter((card) => card.is_due)
    .map((card): LearningItemRef => ({ itemType: 'phrase', itemId: card.id }));
  const mistakes = memory.mistakes
    .filter((mistake) => mistake.is_due)
    .map((mistake): LearningItemRef => ({ itemType: 'mistake', itemId: mistake.id }));
  return [...phrases, ...mistakes].find((ref) => !answered.includes(dueKey(ref)));
}
