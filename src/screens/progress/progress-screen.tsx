import { ProgressSection } from '@/features/progress';
import { ActivityCard } from '@/features/speaking-activity';

export function ProgressScreen() {
  return (
    <div className="mx-auto flex max-w-6xl flex-col gap-3">
      <ProgressSection />
      <ActivityCard />
    </div>
  );
}
