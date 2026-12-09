export type LockInScreenProps = {
  readonly sessionId: number;
  readonly micBlockedReason: string | null;
  readonly onLeave: () => void;
  readonly onDone?: () => void;
  readonly onRehearse: (sessionId: number) => void;
};
