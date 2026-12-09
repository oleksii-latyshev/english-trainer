import type { ConnectorCard } from '../../types';

export function timesLine(card: Pick<ConnectorCard, 'in_session' | 'aim'>): string {
  const times = card.in_session === 1 ? 'time' : 'times';
  return `${card.in_session} ${times} today · aim ${card.aim}`;
}

export function streakLine(card: Pick<ConnectorCard, 'streak' | 'needed' | 'aim'>): string {
  const times = card.aim === 2 ? 'twice' : `${card.aim} times`;
  return `${card.streak} of ${card.needed} conversations with it at least ${times}`;
}

export function resultLine(card: Pick<ConnectorCard, 'in_session' | 'is_done'>): string | null {
  if (card.is_done) return 'Done. It is part of how you speak now.';
  if (card.in_session === 0) return 'Not yet today. Use it twice next time.';
  return null;
}
