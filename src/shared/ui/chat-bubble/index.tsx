import type { ReactNode } from 'react';
import type { VariantProps } from 'tailwind-variants';
import { chatBubble } from './styles';

type Props = VariantProps<typeof chatBubble> & {
  author: string;
  className?: string;
  children: ReactNode;
};

export function ChatBubble({ side, author, className, children }: Props) {
  return (
    <p className={chatBubble({ side, className })} data-slot="chat-bubble">
      <span className="sr-only">{author}: </span>
      {children}
    </p>
  );
}
