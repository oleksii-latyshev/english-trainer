import type { PromptStatus } from '@/core/check-in';
import { Button } from '@/shared/ui/button';
import { GlassInset } from '@/shared/ui/glass-inset';
import { CHECK_IN_SETTINGS_PATH } from '../../helpers/app-paths';
import { type FooterAction, footerActionLabel, footerCopy } from '../../helpers/footer-copy';
import { usePanelCommands } from '../../model/use-panel';

type Props = { status: PromptStatus };

export function PanelFooter({ status }: Props) {
  const commands = usePanelCommands();
  const copy = footerCopy(status);
  const actions: Record<FooterAction, () => void> = {
    busy: commands.snooze,
    resume: commands.resume,
    settings: () => commands.openApp(CHECK_IN_SETTINGS_PATH),
  };
  if (copy.isNotice) {
    return (
      <GlassInset role="status">
        <p className="text-muted m-0 text-xs">{copy.line}</p>
      </GlassInset>
    );
  }
  return (
    <footer className="flex min-h-8 items-center gap-2 px-1">
      <p className="text-faint m-0 flex-1 text-xs" role="status">
        {copy.line}
      </p>
      {copy.action !== null && (
        <Button onClick={actions[copy.action]} size="sm" tone="quiet">
          {footerActionLabel(copy.action)}
        </Button>
      )}
    </footer>
  );
}
