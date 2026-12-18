import { GlassInset } from '@/shared/ui/glass-inset';

type Props = { children: string };

export function CardNote({ children }: Props) {
  return (
    <p className="text-caption text-muted m-0" role="status">
      {children}
    </p>
  );
}

export function CardAlert({ children }: Props) {
  return (
    <GlassInset role="alert" tone="warn">
      <p className="text-caption m-0">{children}</p>
    </GlassInset>
  );
}
