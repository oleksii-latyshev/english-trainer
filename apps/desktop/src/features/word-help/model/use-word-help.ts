import { RegistryContext, useAtom, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import { isAskingWordAtom, wordAnswerAtom, wordDraftAtom, wordHelpAtom } from './atoms';
import { askWord, closeWordHelp, openWordHelp } from './commands';

export function useIsAskingWord(): boolean {
  return useAtomValue(isAskingWordAtom);
}

export function useWordAnswer() {
  return useAtomValue(wordAnswerAtom);
}

export function useWordHelp() {
  const registry = useContext(RegistryContext);
  const [draft, setDraft] = useAtom(wordDraftAtom);
  return {
    state: useAtomValue(wordHelpAtom),
    draft,
    setDraft,
    open: () => openWordHelp(registry),
    close: () => closeWordHelp(registry),
    ask: () => askWord(registry),
  };
}
