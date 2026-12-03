export type EntranceStep = 'session' | 'eva' | 'message' | 'help' | 'composer';

const DROP = 'animate-drop-in motion-reduce:[--drop:0px]';
const REDUCED_NO_DELAY = 'motion-reduce:[animation-delay:0ms]';

const STEP_CLASS: Record<EntranceStep, string> = {
  session: DROP,
  eva: `${DROP} [--drop:0px]`,
  message: `${DROP} ${REDUCED_NO_DELAY} [animation-delay:200ms]`,
  help: `${DROP} ${REDUCED_NO_DELAY} [animation-delay:400ms]`,
  composer: `${DROP} ${REDUCED_NO_DELAY} [animation-delay:550ms]`,
};

export function entranceClass(isEntering: boolean, step: EntranceStep): string {
  return isEntering ? STEP_CLASS[step] : '';
}
