import { Button as BaseButton } from '@base-ui/react/button';
import { ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { quietRow } from './styles';

const {
  root,
  icon: iconSlot,
  copy,
  title: titleSlot,
  subtitle: subtitleSlot,
  trailing,
} = quietRow();

type Props = {
  icon: ReactNode;
  title: string;
  subtitle?: string;
  trailing?: ReactNode;
  onClick: () => void;
};

export function QuietRow({ icon, title, subtitle, trailing: trailingContent, onClick }: Props) {
  return (
    <BaseButton className={root()} onClick={onClick} type="button">
      <span aria-hidden="true" className={iconSlot()}>
        {icon}
      </span>
      <span className={copy()}>
        <span className={titleSlot()}>{title}</span>
        {subtitle !== undefined && <span className={subtitleSlot()}>{subtitle}</span>}
      </span>
      <span className={trailing()}>
        {trailingContent}
        <ChevronRight aria-hidden="true" className="text-faint size-4" />
      </span>
    </BaseButton>
  );
}
