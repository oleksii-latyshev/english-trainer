import { Effect, Stream } from 'effect';
import { readTextSelection } from '../helpers/selection-reader';
import { lookupCommandAtom } from './atoms';
import { resetTranslation, selectText } from './commands';
import { runtime } from './runtime';

const SELECTION_EVENTS = ['selectionchange', 'mouseup', 'keyup'] as const;

export const translationSessionAtom = runtime.atom((get) => {
  const { registry } = get;
  get.mount(lookupCommandAtom);
  get.addFinalizer(() => resetTranslation(registry));
  return Effect.gen(function* () {
    const changes = SELECTION_EVENTS.map((name) => Stream.fromEventListener<Event>(document, name));
    yield* Stream.mergeAll(changes, { concurrency: 'unbounded' }).pipe(
      Stream.runForEach((event) =>
        Effect.sync(() =>
          selectText(registry, readTextSelection(), event.type !== 'selectionchange'),
        ),
      ),
    );
  });
});
