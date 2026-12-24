import type { CheckInSettings } from '@/core/check-in';

type NudgeChoice = Pick<CheckInSettings, 'nudges' | 'card'>;

const ASKS_FOR_FOCUS =
  'You will be asked to share your Focus status, so the card can wait while Focus is on.';

export function nudgeText({ card }: NudgeChoice): string {
  return card
    ? `A quiet card when it's a good moment. ${ASKS_FOR_FOCUS}`
    : "A quiet notification when it's a good moment. You will be asked to allow notifications.";
}

export function cardText({ nudges }: NudgeChoice): string {
  const card = 'Instead of a notification. It never takes your keyboard until you type.';
  return nudges ? `${card} ${ASKS_FOR_FOCUS}` : card;
}
