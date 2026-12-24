export type RetellScreenProps = {
  readonly micBlockedReason: string | null;
  readonly onOpenDebrief: (sessionId: number) => void;
  readonly onLeave: () => void;
};
