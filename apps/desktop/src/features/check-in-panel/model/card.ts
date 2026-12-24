import { type Context, Effect, Stream } from 'effect';
import { Atom, type AtomRegistry } from 'effect/reactivity';
import { cancelListening, captureStateAtom, resetCapture } from '@/core/answer-capture';
import {
  type CardKind,
  CHECK_IN,
  type CheckInFailure,
  CheckInService,
  checkInRuntime,
} from '@/core/check-in';
import { busyUntilLabel } from '../helpers/card-copy';
import { OFFER_MS, OFFER_TICK_MS, offerStep } from '../helpers/offer-timer';
import type { CardLeave, CardState } from '../types';
import { sayItStateAtom, startSayIt } from './say-it';
import { selfTalkStateAtom, startSelfTalk } from './self-talk';

const FOLD_MS = 3000;
const SLIDE_OUT_MS = 400;

export const cardAtom = Atom.keepAlive(Atom.make<CardState>({ tag: 'hidden' }));
const cardLeavingAtom = Atom.keepAlive(Atom.make(false));
export const cardTypingAtom = Atom.keepAlive(Atom.make(false));
export const cardHoverAtom = Atom.keepAlive(Atom.make(false));
export const offerRemainingAtom = Atom.keepAlive(Atom.make(OFFER_MS));
const offerEngagedAtom = Atom.keepAlive(Atom.make(false));

export const offerRunningAtom = Atom.make((get) => {
  const card = get(cardAtom);
  return (
    card.tag === 'open' &&
    !get(cardLeavingAtom) &&
    !get(offerEngagedAtom) &&
    isOfferReady(get(captureStateAtom).tag, get(cardTypingAtom), card.kind, {
      sayIt: get(sayItStateAtom).tag,
      selfTalk: get(selfTalkStateAtom).tag,
    })
  );
});

type StateTags = { readonly sayIt: string; readonly selfTalk: string };

function isOfferReady(
  capture: string,
  isTyping: boolean,
  kind: CardKind,
  tags: StateTags,
): boolean {
  if (capture !== 'idle' || isTyping) return false;
  return kind === 'self_talk'
    ? tags.selfTalk === 'speaking'
    : tags.sayIt === 'asking' || tags.sayIt === 'none' || tags.sayIt === 'failed';
}

function isOfferLoading(kind: CardKind, tags: StateTags): boolean {
  return kind === 'construction' && tags.sayIt === 'loading';
}

function outcomeOf(
  service: Context.Service.Shape<typeof CheckInService>,
  leave: CardLeave,
): Effect.Effect<void, CheckInFailure> {
  switch (leave) {
    case 'later':
      return service.putOff;
    case 'busy':
      return service.snooze;
    case 'ignored':
      return service.ignore;
    case 'done':
      return Effect.void;
  }
}

const leaveCardAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('leaveCheckInCard')(function* (leave: CardLeave, get: Atom.FnContext) {
      const { registry } = get;
      if (registry.get(cardLeavingAtom)) return;
      registry.set(cardLeavingAtom, true);
      const service = yield* CheckInService;
      yield* outcomeOf(service, leave).pipe(Effect.catch(() => Effect.void));
      yield* service.dismissCard.pipe(Effect.catch(() => Effect.void));
      yield* Effect.sleep(SLIDE_OUT_MS);
      registry.set(cardAtom, { tag: 'hidden' });
    }),
    { reactivityKeys: CHECK_IN },
  ),
);

function openCard(registry: AtomRegistry.AtomRegistry, kind: CardKind, phrase?: string) {
  Atom.batch(() => {
    registry.set(cardLeavingAtom, false);
    registry.set(cardTypingAtom, false);
    registry.set(cardHoverAtom, false);
    registry.set(offerEngagedAtom, false);
    registry.set(offerRemainingAtom, OFFER_MS);
    registry.set(cardAtom, { tag: 'open', kind });
  });
  if (kind === 'construction') {
    startSayIt(registry, phrase);
    return;
  }
  resetCapture(registry);
  startSelfTalk(registry);
}

export function leaveCard(registry: AtomRegistry.AtomRegistry, leave: CardLeave) {
  registry.set(leaveCardAtom, leave);
}

export function foldCard(
  registry: AtomRegistry.AtomRegistry,
  leave: Extract<CardLeave, 'later' | 'busy'>,
) {
  const card = registry.get(cardAtom);
  if (card.tag !== 'open') return;
  cancelListening(registry);
  registry.set(cardAtom, {
    tag: 'folded',
    kind: card.kind,
    leave,
    until: busyUntilLabel(Date.now()),
  });
}

export function undoFold(registry: AtomRegistry.AtomRegistry) {
  const card = registry.get(cardAtom);
  if (card.tag === 'folded') registry.set(cardAtom, { tag: 'open', kind: card.kind });
}

export function closeCard(registry: AtomRegistry.AtomRegistry) {
  const card = registry.get(cardAtom);
  if (card.tag !== 'open') return;
  const answered =
    card.kind === 'self_talk'
      ? registry.get(selfTalkStateAtom).tag !== 'speaking'
      : ['checking', 'done'].includes(registry.get(sayItStateAtom).tag);
  if (answered) {
    leaveCard(registry, 'done');
    return;
  }
  foldCard(registry, 'later');
}

function tickOffer(registry: AtomRegistry.AtomRegistry) {
  const card = registry.get(cardAtom);
  if (card.tag !== 'open' || registry.get(cardLeavingAtom) || registry.get(offerEngagedAtom)) {
    return;
  }
  const tags: StateTags = {
    sayIt: registry.get(sayItStateAtom).tag,
    selfTalk: registry.get(selfTalkStateAtom).tag,
  };
  if (isOfferLoading(card.kind, tags)) return;
  if (!registry.get(offerRunningAtom)) {
    registry.set(offerEngagedAtom, true);
    return;
  }
  if (registry.get(cardHoverAtom)) return;
  const remaining = offerStep(registry.get(offerRemainingAtom));
  registry.set(offerRemainingAtom, remaining);
  if (remaining === 0) leaveCard(registry, 'ignored');
}

export const offerTimerAtom = checkInRuntime.atom((get) =>
  Stream.tick(`${OFFER_TICK_MS} millis`).pipe(
    Stream.runForEach(() => Effect.sync(() => tickOffer(get.registry))),
  ),
);

export const foldWatcherAtom = checkInRuntime.atom((get) => {
  const card = get(cardAtom);
  if (card.tag !== 'folded') return Effect.void;
  return Effect.sleep(FOLD_MS).pipe(
    Effect.andThen(Effect.sync(() => leaveCard(get.registry, card.leave))),
  );
});

export const cardOffersAtom = checkInRuntime.atom((get) =>
  Effect.flatMap(CheckInService, (service) =>
    Stream.runForEach(service.cardOffers, (kind) =>
      service.overview.pipe(
        Effect.map((overview) => overview.phrase_of_hour.phrase),
        Effect.catch(() => Effect.succeed(undefined)),
        Effect.flatMap((phrase) =>
          Effect.sync(() =>
            openCard(get.registry, kind, kind === 'construction' ? phrase : undefined),
          ),
        ),
      ),
    ),
  ),
);

export const cardKeyboardAtom = checkInRuntime.atom((get) => {
  const wanted = get(cardTypingAtom);
  return Effect.flatMap(CheckInService, (service) =>
    service.takeCardKeyboard(wanted).pipe(Effect.catch(() => Effect.void)),
  );
});

export const fitCardAtom = Atom.keepAlive(
  checkInRuntime.fn(
    Effect.fn('fitCheckInCard')(function* (height: number) {
      const service = yield* CheckInService;
      yield* service.fitCard(height);
    }),
  ),
);
