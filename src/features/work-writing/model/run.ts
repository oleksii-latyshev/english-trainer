import { Effect } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { ipcFailureMessage, type WorkKind } from '@/core/ipc';
import { toast } from '@/shared/ui/toast';
import { WorkWritingService } from '../services/work-writing-service';
import type { WorkFailure, WorkSituationView } from '../types';
import { checkFailureAtom, draftAtom, PICK, stageAtom } from './atoms';
import { runtime } from './runtime';
import { cancelSpoken } from './spoken';

const SITUATION_FAILED = 'Could not prepare a situation. Please try again.';
const CHECK_FAILED = 'Could not check your message right now. Your draft is kept.';

function isStillChecking(get: Atom.FnContext, draft: string) {
  const stage = get.registry.get(stageAtom);
  return stage.tag === 'checking' && stage.draft === draft;
}

type Situation = { readonly kind: WorkKind; readonly offset: number };

export const openSituationAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('openWorkSituation')(function* (input: Situation, get: Atom.FnContext) {
      const service = yield* WorkWritingService;
      get.set(stageAtom, { tag: 'loading', ...input });
      get.set(draftAtom, '');
      get.set(checkFailureAtom, null);
      yield* service.situation(input.kind, input.offset).pipe(
        Effect.tap((situation) =>
          Effect.sync(() => get.set(stageAtom, { tag: 'write', ...input, situation })),
        ),
        Effect.tapError((failure: WorkFailure) =>
          Effect.sync(() => {
            get.set(stageAtom, PICK);
            toast.danger(ipcFailureMessage(failure, SITUATION_FAILED));
          }),
        ),
        Effect.ignore,
      );
    }),
  ),
);

type Check = { readonly situation: WorkSituationView; readonly draft: string };

export const checkMessageAtom = runtime
  .fn(
    Effect.fn('checkWorkMessage')(function* (input: Check, get: Atom.FnContext) {
      const service = yield* WorkWritingService;
      const stage = get.registry.get(stageAtom);
      if (stage.tag !== 'write') return;
      const { kind, offset } = stage;
      get.set(checkFailureAtom, null);
      get.set(stageAtom, { tag: 'checking', kind, offset, ...input });
      yield* service.checkMessage(input.situation, input.draft).pipe(
        Effect.tap((feedback) =>
          Effect.sync(() => {
            if (!isStillChecking(get, input.draft)) return;
            get.set(stageAtom, { tag: 'feedback', kind, offset, feedback });
          }),
        ),
        Effect.tapError((failure: WorkFailure) =>
          Effect.sync(() => {
            if (!isStillChecking(get, input.draft)) return;
            get.set(checkFailureAtom, ipcFailureMessage(failure, CHECK_FAILED));
            get.set(stageAtom, { tag: 'write', kind, offset, situation: input.situation });
          }),
        ),
        Effect.ignore,
      );
    }),
  )
  .pipe(Atom.keepAlive);

export function cancelCheck(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'checking') return;
  registry.set(checkMessageAtom, Atom.Interrupt);
  const { kind, offset, situation } = stage;
  registry.set(stageAtom, { tag: 'write', kind, offset, situation });
}

export function startSaying(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'feedback') return;
  registry.set(stageAtom, { ...stage, tag: 'say', index: 0, step: { tag: 'read' }, results: [] });
}

export function hideAndSay(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'say') return;
  registry.set(stageAtom, { ...stage, step: { tag: 'hidden', isPeeking: false } });
}

export function peek(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'say' || stage.step.tag !== 'hidden') return;
  registry.set(stageAtom, { ...stage, step: { tag: 'hidden', isPeeking: !stage.step.isPeeking } });
}

export function sayAgain(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'say') return;
  registry.set(stageAtom, { ...stage, step: { tag: 'read' } });
}

export function nextPart(registry: AtomRegistry.AtomRegistry) {
  const stage = registry.get(stageAtom);
  if (stage.tag !== 'say' || stage.step.tag !== 'checked') return;
  const results = [...stage.results, stage.step.check];
  if (stage.index + 1 >= stage.feedback.parts.length) {
    const { kind, offset, feedback } = stage;
    registry.set(stageAtom, { tag: 'done', kind, offset, feedback, results });
    return;
  }
  registry.set(stageAtom, { ...stage, index: stage.index + 1, step: { tag: 'read' }, results });
}

export function leaveToPick(registry: AtomRegistry.AtomRegistry) {
  cancelSpoken(registry);
  registry.set(stageAtom, PICK);
}
