export type RehearseScreenProps = {
  readonly sessionId: number | null;
  readonly micBlockedReason: string | null;
  readonly onLeave: () => void;
};
