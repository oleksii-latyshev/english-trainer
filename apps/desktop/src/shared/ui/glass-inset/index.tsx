import type { ReactNode } from 'react';
import type { VariantProps } from 'tailwind-variants';
import { glassInset } from './styles';

type Props = VariantProps<typeof glassInset> & {
  role?: 'alert' | 'status';
  className?: string;
  children: ReactNode;
};

export function GlassInset({ tone, role, className, children }: Props) {
  return (
    <div className={glassInset({ tone, className })} role={role}>
      {children}
    </div>
  );
}
