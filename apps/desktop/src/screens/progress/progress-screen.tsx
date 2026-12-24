import { ProgressSection } from '@/features/progress';
import { ActivityCard } from '@/features/speaking-activity';
import type { ProgressScreenProps } from './types';

export function ProgressScreen({ onOpenRetell }: ProgressScreenProps) {
  return (
    <div className="mx-auto flex max-w-6xl flex-col gap-3">
      <ProgressSection onOpenRetell={onOpenRetell} />
      <ActivityCard />
    </div>
  );
}
