import type { ReactNode } from 'react';

type Props = { passed: boolean; title: string; children?: ReactNode };

export function PhraseNote({ passed, title, children }: Props) {
  const tone = passed ? 'border-ok-line bg-ok-bg' : 'border-warn-line bg-warn-soft';
  return (
    <div
      className={`rounded-control flex w-full flex-col gap-2 border px-5 py-4 text-left ${tone}`}
      role="status"
    >
      <b className={passed ? 'text-ok' : 'text-warn-text'}>{title}</b>
      {children}
    </div>
  );
}
