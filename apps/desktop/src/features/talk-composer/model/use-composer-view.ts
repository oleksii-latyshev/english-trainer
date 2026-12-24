import { useAtomValue } from '@effect/atom-react';
import { useState } from 'react';
import { canEditDraft, canOfferTypeInstead } from '../helpers/composer-draft';
import { useTurn } from './use-composer';
import { interactionAtom, isLockedAtom, isPracticeBusyAtom } from './view-atoms';

export function useComposerView() {
  const { state, draft, isSending } = useTurn();
  const interaction = useAtomValue(interactionAtom);
  const isLocked = useAtomValue(isLockedAtom);
  const isBusy = useAtomValue(isPracticeBusyAtom);
  const [isTyping, setIsTyping] = useState(false);
  const isEditing = canEditDraft(state, draft.text.trim().length > 0, isTyping, interaction);
  const label =
    interaction !== 'writing' && state.tag === 'review'
      ? 'What we heard — edit if needed'
      : 'Your answer to Eva';

  return {
    state,
    draft,
    isSending,
    interaction,
    isLocked,
    isBusy,
    isTyping,
    isEditing,
    canTypeInstead: canOfferTypeInstead(state, isEditing, interaction),
    label,
    startTyping: () => setIsTyping(true),
  };
}
