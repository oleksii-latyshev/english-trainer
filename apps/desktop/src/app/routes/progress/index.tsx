import { useNavigate } from '@tanstack/react-router';
import { ProgressScreen } from '@/screens/progress';
import { RETELL_PATH } from '@/screens/retell';

export function ProgressRoute() {
  const navigate = useNavigate();
  return <ProgressScreen onOpenRetell={() => void navigate({ to: RETELL_PATH })} />;
}
