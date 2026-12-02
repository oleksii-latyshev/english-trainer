import { Button } from '@/shared/ui/button';
import { selectionSummary } from '../../helpers/selection-summary';
import type { PracticeSelection } from '../../types';

type Props = {
  selection: PracticeSelection;
  isOpen: boolean;
  panelId: string;
  onToggle: () => void;
};

export function SelectionLine({ selection, isOpen, panelId, onToggle }: Props) {
  return (
    <div className="flex flex-wrap items-center justify-center gap-1.5">
      <p className="text-control text-muted m-0">{selectionSummary(selection)}</p>
      <Button
        aria-controls={panelId}
        aria-expanded={isOpen}
        onClick={onToggle}
        size="sm"
        tone="ghost"
      >
        {isOpen ? 'Done' : 'Change'}
      </Button>
    </div>
  );
}
