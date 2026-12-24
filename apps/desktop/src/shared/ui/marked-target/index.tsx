import type { VariantProps } from 'tailwind-variants';
import { markedTarget } from './styles';

type Props = VariantProps<typeof markedTarget> & {
  before: string;
  mark: string;
  after: string;
};

export function MarkedTarget({ before, mark, after, tone }: Props) {
  return (
    <>
      {before}
      {mark !== '' && <mark className={markedTarget({ tone })}>{mark}</mark>}
      {after}
    </>
  );
}
