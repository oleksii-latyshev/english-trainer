import { useAtomValue } from '@effect/atom-react';
import type { ConversationProvider } from '@/core/ipc';
import { offersAppleOnDeviceAtom } from '@/core/platform';
import { FormRowDescription, FormRowTitle } from '@/shared/ui/form-row';
import { PROVIDER_CARDS } from './constants';

type Props = {
  provider: ConversationProvider;
  disabled: boolean;
  onChoose: (provider: ConversationProvider) => void;
};

export function ProviderChoice({ provider, disabled, onChoose }: Props) {
  const offersApple = useAtomValue(offersAppleOnDeviceAtom);
  const cards = PROVIDER_CARDS.filter((card) => card.id !== 'apple' || offersApple);
  return (
    <div
      aria-label="Conversation AI provider"
      className="border-line flex flex-col gap-2 border-t px-5 pt-3 pb-4"
      role="radiogroup"
    >
      {cards.map((card) => (
        <label
          className="border-line bg-surface has-checked:border-accent-line has-checked:bg-accent-soft has-focus-visible:outline-accent relative flex cursor-pointer items-start gap-3 rounded-2xl border p-3.5 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-disabled:cursor-default has-disabled:opacity-60"
          key={card.id}
        >
          <input
            checked={provider === card.id}
            className="peer sr-only"
            disabled={disabled}
            name="conversation-provider"
            onChange={() => onChoose(card.id)}
            type="radio"
            value={card.id}
          />
          <span
            aria-hidden="true"
            className="border-faint peer-checked:border-accent peer-checked:bg-accent mt-0.5 size-4 flex-none rounded-full border-2 peer-checked:shadow-[inset_0_0_0_3px_var(--color-background)]"
          />
          <span className="min-w-0">
            <FormRowTitle>
              {card.name}
              {card.badge && (
                <span className="bg-accent text-on-accent ml-1.5 rounded-full px-2 py-0.5 text-[11px] font-bold">
                  {card.badge}
                </span>
              )}
              {card.isLegacy && <span className="text-caption text-faint"> · legacy</span>}
            </FormRowTitle>
            <FormRowDescription>{card.description}</FormRowDescription>
          </span>
        </label>
      ))}
    </div>
  );
}
