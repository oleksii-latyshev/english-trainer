export const SELF_FIX_TITLE = 'Fix it yourself';

export const SELF_FIX_INSTRUCTION = 'Change the marked part. Type it or say it.';

export function stepGainLine(step: number): string {
  return `Counts as a stronger pass · moves to step ${step} of 4 in Mistakes`;
}
