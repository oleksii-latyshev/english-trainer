import { Effect, Option } from 'effect';
import { AsyncResult, Atom } from 'effect/reactivity';
import { NotionService } from '../services/notion-service';
import type { NotionFailure } from '../types';
import { runtime } from './runtime';

const NOTION = ['notion-export'];
const SYNC_POLL = '1500 millis';

export const notionStatusAtom = runtime
  .atom(
    Effect.gen(function* () {
      const service = yield* NotionService;
      return yield* service.status;
    }),
  )
  .pipe(Atom.runtime.withReactivity(NOTION));

export const notionSyncWatchAtom = runtime.atom((get) => {
  const status = get(notionStatusAtom);
  const isSyncing = Option.exists(AsyncResult.value(status), (value) => value.is_syncing);
  if (AsyncResult.isWaiting(status) || !isSyncing) return Effect.void;
  return Effect.sleep(SYNC_POLL).pipe(
    Effect.andThen(Effect.sync(() => get.refresh(notionStatusAtom))),
  );
});

export const notionTokenDraftAtom = Atom.make('');

type Action = 'connect' | 'disconnect' | 'sync';

const lastActionAtom = Atom.make<Action>('connect');

export const connectNotionAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('connectNotion')(function* (token: string, get: Atom.FnContext) {
      get.set(lastActionAtom, 'connect');
      const service = yield* NotionService;
      yield* service.connect(token);
      get.set(notionTokenDraftAtom, '');
    }),
    { reactivityKeys: NOTION },
  ),
);

export const disconnectNotionAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('disconnectNotion')(function* (_: undefined, get: Atom.FnContext) {
      get.set(lastActionAtom, 'disconnect');
      const service = yield* NotionService;
      yield* service.disconnect;
    }),
    { reactivityKeys: NOTION },
  ),
);

export const syncNotionAtom = Atom.keepAlive(
  runtime.fn(
    Effect.fn('syncNotion')(function* (_: undefined, get: Atom.FnContext) {
      get.set(lastActionAtom, 'sync');
      const service = yield* NotionService;
      yield* service.syncNow;
    }),
    { reactivityKeys: NOTION },
  ),
);

export const notionIsBusyAtom = Atom.make(
  (get) =>
    AsyncResult.isWaiting(get(connectNotionAtom)) ||
    AsyncResult.isWaiting(get(disconnectNotionAtom)) ||
    AsyncResult.isWaiting(get(syncNotionAtom)),
);

function settledFailure<A>(
  result: AsyncResult.AsyncResult<A, NotionFailure>,
): Option.Option<NotionFailure> {
  return AsyncResult.isWaiting(result) ? Option.none() : AsyncResult.error(result);
}

export const notionFailureAtom = Atom.make((get) => {
  const actions = {
    connect: connectNotionAtom,
    disconnect: disconnectNotionAtom,
    sync: syncNotionAtom,
  };
  const lastAction = get(actions[get(lastActionAtom)]);
  return Option.orElse(settledFailure(lastAction), () => settledFailure(get(notionStatusAtom)));
});
