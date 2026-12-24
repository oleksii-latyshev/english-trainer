import { RegistryContext } from '@effect/atom-react';
import { useContext } from 'react';
import {
  fitPanelAtom,
  goHome,
  hidePanelAtom,
  nextDue,
  openAppAtom,
  openDue,
  openFocus,
  openSayIt,
  openSelfTalk,
  openTalk,
  resumeAtom,
  snoozeAtom,
} from './commands';
import { retrySayIt, submitSayItTyped } from './say-it';
import { findFixesAtom } from './self-talk';
import { finishTalkAtom, sendTalkAnswer } from './talk';

export function usePanelCommands() {
  const registry = useContext(RegistryContext);
  return {
    hide: () => registry.set(hidePanelAtom, undefined),
    snooze: () => registry.set(snoozeAtom, undefined),
    resume: () => registry.set(resumeAtom, undefined),
    fit: (height: number) => registry.set(fitPanelAtom, height),
    openApp: (path?: string) => registry.set(openAppAtom, path),
    home: () => goHome(registry),
    openTalk: () => openTalk(registry, 'talk'),
    openFocusTalk: () => openTalk(registry, 'focus'),
    openSelfTalk: () => openSelfTalk(registry),
    openDue: () => openDue(registry),
    openFocus: () => openFocus(registry),
    openSayIt: (phrase?: string) => openSayIt(registry, phrase),
    retrySayIt: () => retrySayIt(registry),
    submitSayItTyped: (answer: string) => submitSayItTyped(registry, answer),
    nextDue: () => nextDue(registry),
    finishTalk: () => registry.set(finishTalkAtom, undefined),
    retryTalk: (text: string) => sendTalkAnswer(registry, text),
    retrySelfTalk: (transcript: string) => registry.set(findFixesAtom, transcript),
  };
}
