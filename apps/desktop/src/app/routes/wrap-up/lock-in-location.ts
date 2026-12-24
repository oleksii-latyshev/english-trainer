export function lockInLocation(sessionId: number) {
  return { to: '/lock-in/$sessionId', params: { sessionId: String(sessionId) } } as const;
}
