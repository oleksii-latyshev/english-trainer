import { expect, it } from 'bun:test';
import { Effect, Layer } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { type CaptureState, captureStateAtom } from '@/core/answer-capture';
import { CheckInService, checkInOverviewAtom, checkInRuntime } from '@/core/check-in';
import { constructionOutcomeAtom, constructionWatcherAtom } from '../model/construction';
import { findFixesAtom, selfTalkStateAtom } from '../model/self-talk';

const REVIEW_TIME = '60 millis';

const overview = { construction: { id: 'used-to' } };

const service = {
  overview: Effect.succeed(overview),
  tryConstruction: () => Effect.succeed({ used: true }).pipe(Effect.delay(REVIEW_TIME)),
  selfTalk: () => Effect.succeed({ fixes: [] }).pipe(Effect.delay(REVIEW_TIME)),
  finish: Effect.void,
} as unknown as CheckInService['Service'];

function makeRegistry() {
  return AtomRegistry.make({
    defaultIdleTTL: 20,
    initialValues: [
      [
        checkInRuntime.layer,
        Layer.succeed(CheckInService, service).pipe(Layer.provideMerge(Reactivity.layer)),
      ],
    ],
  });
}

function spoken(text: string): CaptureState {
  return { tag: 'transcript', text, durationMs: 4000, speechStoppedAtMs: 4000 } as CaptureState;
}

it('finds the fixes of a self-talk when the review takes longer than the idle time', async () => {
  const registry = makeRegistry();
  registry.mount(selfTalkStateAtom);

  registry.set(findFixesAtom, 'I go to office yesterday.');
  await Bun.sleep(150);

  expect(registry.get(selfTalkStateAtom).tag).toBe('done');
});

it('shows the outcome of a construction when the check takes longer than the idle time', async () => {
  const registry = makeRegistry();
  registry.mount(checkInOverviewAtom);
  registry.mount(constructionOutcomeAtom);
  registry.mount(captureStateAtom);
  await Effect.runPromise(AtomRegistry.getResult(registry, checkInOverviewAtom));
  registry.mount(constructionWatcherAtom);

  registry.set(captureStateAtom, spoken('I used to live in Kyiv.'));
  await Bun.sleep(150);

  expect(registry.get(constructionOutcomeAtom)).toEqual({
    sentence: 'I used to live in Kyiv.',
    used: true,
  });
});
