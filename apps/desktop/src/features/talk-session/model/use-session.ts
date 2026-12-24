import { RegistryContext, useAtomMount, useAtomValue } from '@effect/atom-react';
import { useContext } from 'react';
import {
  finishPracticeAtom,
  type PracticePhase,
  practiceErrorAtom,
  practiceStateAtom,
  sessionClockAtom,
  transitionPhaseAtom,
} from '@/core/practice-session';
import {
  endCall,
  muteCall,
  pauseMicrophone,
  resumeMicrophone,
  unmuteCall,
} from '@/core/practice-turn';

export function useSessionClock() {
  useAtomMount(sessionClockAtom);
}

export function useSessionCommands() {
  const registry = useContext(RegistryContext);
  return {
    finish: () => registry.set(finishPracticeAtom, undefined),
    transition: (phase: PracticePhase) => registry.set(transitionPhaseAtom, phase),
    pauseMicrophone: () => pauseMicrophone(registry),
    resumeMicrophone: () => resumeMicrophone(registry),
    mute: () => muteCall(registry),
    unmute: () => unmuteCall(registry),
    endCall: () => endCall(registry),
  };
}

export function useSessionState() {
  return {
    state: useAtomValue(practiceStateAtom),
    error: useAtomValue(practiceErrorAtom),
  };
}
