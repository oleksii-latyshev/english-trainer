import { Button } from '@/shared/ui/button';
import { usePanelCommands } from '../../model/use-panel';

export function PanelFooter() {
  const commands = usePanelCommands();
  return (
    <footer className="flex flex-none items-center justify-center gap-2 pt-1">
      <Button onClick={commands.hide} size="sm" tone="quiet">
        Not now
      </Button>
      <Button onClick={commands.snooze} size="sm" tone="quiet">
        Snooze 1 h
      </Button>
      <Button onClick={() => commands.openApp()} size="sm" tone="quiet">
        Open app
      </Button>
    </footer>
  );
}
