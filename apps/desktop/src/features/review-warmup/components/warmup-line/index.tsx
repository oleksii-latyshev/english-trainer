import { Switch } from '@/shared/ui/switch';
import { warmupLabel } from '../../helpers/warmup-label';

type Props = {
  dueCount: number;
  warmupFirst: boolean;
  disabled: boolean;
  onWarmupFirstChange: (warmupFirst: boolean) => void;
};

export function WarmupLine({ dueCount, warmupFirst, disabled, onWarmupFirstChange }: Props) {
  return (
    <Switch
      checked={warmupFirst}
      className="text-caption text-muted justify-center"
      disabled={disabled}
      label={warmupLabel(dueCount)}
      onCheckedChange={onWarmupFirstChange}
    />
  );
}
