import { useCallSummary } from '@/features/talk-dialogue';
import { Chip } from '@/shared/ui/chip';

export function CallChips() {
  const { noted, isBackupReply } = useCallSummary();
  return (
    <>
      {noted > 0 && <Chip size="md">{noted} noted for later</Chip>}
      {isBackupReply && (
        <Chip size="md" tone="warning">
          On this Mac
        </Chip>
      )}
    </>
  );
}

export function BackupNote() {
  const { isBackupReply } = useCallSummary();
  if (!isBackupReply) return null;
  return (
    <p className="text-caption text-warn-text m-0 text-center">
      Gemini did not answer, so Eva replied from this Mac. Nothing is lost.
    </p>
  );
}
