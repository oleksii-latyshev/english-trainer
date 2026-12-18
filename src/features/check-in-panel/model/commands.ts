import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { CHECK_IN, CheckInService, checkInRuntime } from '@/core/check-in';
import type { TalkKind } from '../types';
import { askNextDue, leaveDueAtom, startDue } from './due';
import { panelViewAtom, showView } from './navigation';
import { startSayIt } from './say-it';
import { startSelfTalk } from './self-talk';
import { startTalkAtom } from './talk';

export const hidePanelAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('hideCheckInPanel')(function* () {
      const service = yield* CheckInService;
      yield* service.hidePanel;
    }),
  ),
);

export const snoozeAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('snoozeCheckIns')(function* () {
      const service = yield* CheckInService;
      yield* service.snooze;
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

export const resumeAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('resumeCheckIns')(function* () {
      const service = yield* CheckInService;
      yield* service.resume;
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

export const fitPanelAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('fitCheckInPanel')(function* (height: number) {
      const service = yield* CheckInService;
      yield* service.fitPanel(height);
    }),
  ),
);

export const openAppAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('openInApp')(function* (path: string | undefined) {
      const service = yield* CheckInService;
      yield* service.openInApp(path);
    }),
  ),
);

export function goHome(registry: AtomRegistry.AtomRegistry) {
  if (registry.get(panelViewAtom) === 'due') registry.set(leaveDueAtom, undefined);
  showView(registry, 'home');
}

export function openSelfTalk(registry: AtomRegistry.AtomRegistry) {
  showView(registry, 'self-talk');
  startSelfTalk(registry);
}

export function openDue(registry: AtomRegistry.AtomRegistry) {
  showView(registry, 'due');
  startDue(registry);
}

export function openSayIt(registry: AtomRegistry.AtomRegistry, phrase?: string) {
  showView(registry, 'say-it');
  startSayIt(registry, phrase);
}

export function openFocus(registry: AtomRegistry.AtomRegistry) {
  showView(registry, 'focus');
}

export function openTalk(registry: AtomRegistry.AtomRegistry, kind: TalkKind) {
  showView(registry, 'talk');
  registry.set(startTalkAtom, kind);
}

export function nextDue(registry: AtomRegistry.AtomRegistry) {
  askNextDue(registry);
}
