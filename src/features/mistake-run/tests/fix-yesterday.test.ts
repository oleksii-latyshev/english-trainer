import { expect, it } from 'bun:test';
import { Effect, Layer, Stream } from 'effect';
import { AtomRegistry, Reactivity } from 'effect/reactivity';
import { Ipc, IpcEvents } from '@/core/ipc';
import { MistakesService, mistakesRuntime } from '@/core/mistakes';
import {
  answerFixYesterdayAtom,
  fixYesterdayLoadAtom,
  fixYesterdayPinAtom,
  fixYesterdaySettledAtom,
  fixYesterdayViewAtom,
} from '../model/fix-yesterday';

const CHECKING = 'Different from our version.';
const SETTLED = 'That works too.';

function card(position: number, note: string | null) {
  return {
    position,
    prompt: {
      mistake_id: position + 1,
      question: 'Who do you work with?',
      context: null,
      said_words: [{ text: 'I', flagged: false }],
      hint_kind: 'tense',
      hint_label: 'Tense',
      hint_line: 'Which time does this talk about?',
      prefill: 'I work with them since May.',
    },
    result: note && {
      passed: note === SETTLED,
      shown: false,
      note,
      keep: 'I have worked with them since May.',
      typed: null,
      explanation: '',
      contrast: [],
      new_step: note === SETTLED ? 2 : null,
    },
    said: null,
  };
}

function makeRegistry() {
  let isAnswered = false;
  const ipc = Layer.succeed(Ipc, {
    invoke: (command) =>
      Effect.sync(() => {
        if (command === 'answer_fix_yesterday') {
          isAnswered = true;
          return { cards: [card(0, CHECKING), card(1, null)] };
        }
        return { cards: [card(0, isAnswered ? SETTLED : null), card(1, null)] };
      }),
  });
  const events = Layer.succeed(IpcEvents, {
    listen: <A>() => Stream.empty as unknown as Stream.Stream<A>,
    listenAll: () => Stream.empty,
  });
  return AtomRegistry.make({
    initialValues: [
      [
        mistakesRuntime.layer,
        MistakesService.layer.pipe(
          Layer.provide(Layer.merge(ipc, events)),
          Layer.provideMerge(Reactivity.layer),
        ),
      ],
    ],
  });
}

async function waitFor(check: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 200 && !check(); attempt += 1) await Bun.sleep(2);
}

it('fills in a background result without moving the card on screen', async () => {
  const registry = makeRegistry();
  registry.mount(fixYesterdayViewAtom);
  registry.mount(fixYesterdayPinAtom);
  registry.mount(fixYesterdaySettledAtom);
  registry.mount(answerFixYesterdayAtom);
  registry.mount(fixYesterdayLoadAtom);
  await waitFor(() => registry.get(fixYesterdayViewAtom) !== null);
  registry.set(fixYesterdayPinAtom, 0);

  registry.set(answerFixYesterdayAtom, {
    position: 0,
    answer: 'I have been working with them since May.',
    input: 'typed',
  });
  function result(position: number) {
    return registry.get(fixYesterdayViewAtom)?.cards[position]?.result ?? null;
  }
  await waitFor(() => result(0)?.note === SETTLED);

  expect(result(0)?.passed).toBe(true);
  expect(result(1)).toBeNull();
  expect(registry.get(fixYesterdayPinAtom)).toBe(0);
});
