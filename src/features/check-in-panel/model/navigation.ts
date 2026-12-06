import { Atom, type AtomRegistry } from 'effect/reactivity';
import { resetCapture } from '@/core/answer-capture';
import { createPlayback } from '@/core/speech';
import type { PanelView } from '../types';

export const panelViewAtom = Atom.keepAlive(Atom.make<PanelView>('home'));

export function showView(registry: AtomRegistry.AtomRegistry, view: PanelView) {
  createPlayback(registry).stop();
  resetCapture(registry);
  registry.set(panelViewAtom, view);
}
