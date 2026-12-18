import { RegistryContext } from '@effect/atom-react';
import { useContext } from 'react';
import {
  goHome,
  hidePanelAtom,
  nextDue,
  openAppAtom,
  openConstruction,
  openDue,
  openFocus,
  openSayIt,
  openSelfTalk,
  openTalk,
  snoozeAndHideAtom,
} from './commands';
import { submitSayItTyped } from './say-it';
import { findFixesAtom } from './self-talk';
import { finishTalkAtom, sendTalkAnswer } from './talk';

export function usePanelCommands() {
  const registry = useContext(RegistryContext);
  return {
    hide: () => registry.set(hidePanelAtom, undefined),
    snooze: () => registry.set(snoozeAndHideAtom, undefined),
    openApp: (path?: string) => registry.set(openAppAtom, path),
    home: () => goHome(registry),
    openTalk: () => openTalk(registry, 'talk'),
    openFocusTalk: () => openTalk(registry, 'focus'),
    openConstruction: () => openConstruction(registry),
    openSelfTalk: () => openSelfTalk(registry),
    openDue: () => openDue(registry),
    openFocus: () => openFocus(registry),
    openSayIt: () => openSayIt(registry),
    submitSayItTyped: (answer: string) => submitSayItTyped(registry, answer),
    nextDue: () => nextDue(registry),
    finishTalk: () => registry.set(finishTalkAtom, undefined),
    retryTalk: (text: string) => sendTalkAnswer(registry, text),
    retrySelfTalk: (transcript: string) => registry.set(findFixesAtom, transcript),
  };
}
