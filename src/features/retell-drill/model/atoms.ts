import { Effect } from 'effect';
import { Atom } from 'effect/reactivity';
import { ipcFailureMessage } from '@/core/ipc';
import { toast } from '@/shared/ui/toast';
import { RetellService } from '../services/retell-service';
import type { DrillPhase } from '../types';
import { runtime } from './runtime';

const REVIEW_FAILED = 'Could not start the review. Please try again.';

export const IDLE_PHASE: DrillPhase = { tag: 'idle' };

export const phaseAtom = Atom.keepAlive(Atom.make<DrillPhase>(IDLE_PHASE));

export const earlyStopAtom = Atom.keepAlive(Atom.make(false));

export const promptOffsetAtom = Atom.keepAlive(Atom.make(0));

export const promptAtom = runtime.atom((get) =>
  Effect.flatMap(RetellService, (service) => service.prompt(get(promptOffsetAtom))),
);

type ReviewInput = { readonly sessionId: number; readonly onStarted: () => void };

export const reviewLastRoundAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('reviewLastRound')(
      function* (input: ReviewInput) {
        const service = yield* RetellService;
        yield* service.reviewLastRound(input.sessionId);
        input.onStarted();
      },
      Effect.tapError((failure) =>
        Effect.sync(() => toast.danger(ipcFailureMessage(failure, REVIEW_FAILED))),
      ),
    ),
  ),
);
