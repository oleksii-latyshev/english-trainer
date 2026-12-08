import type { ReactNode } from 'react';
import type { VariantProps } from 'tailwind-variants';
import { infoCard } from './styles';

type Props = VariantProps<typeof infoCard> & {
  label: string;
  className?: string;
  children: ReactNode;
};

export function InfoCard({ tone, label, className, children }: Props) {
  const { root, label: labelSlot } = infoCard({ tone });
  return (
    <section aria-label={label} className={root({ className })} data-slot="info-card">
      <div className={labelSlot()}>{label}</div>
      {children}
    </section>
  );
}
