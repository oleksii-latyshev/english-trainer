import type { TurnPresentation, TurnState } from '../turn-state';

type CallSignals = {
  readonly isWaitingForWord: boolean;
  readonly canCutIn: boolean;
};

export function callStatus(
  state: TurnState,
  presentation: TurnPresentation,
  { isWaitingForWord, canCutIn }: CallSignals,
): string {
  if (isWaitingForWord) return 'Eva waits while you type';
  if (state.tag === 'paused') return 'You are muted';
  if (state.tag === 'speaking') {
    return canCutIn ? 'Eva is speaking. Cut in any time' : 'Eva is speaking';
  }
  return presentation.stageTitle;
}

export function needsPress(
  state: TurnState,
  flow: { readonly autoListen: boolean; readonly handsFree: boolean },
): boolean {
  if (state.tag === 'paused') return false;
  if (!flow.handsFree || !flow.autoListen) return true;
  return (
    state.tag === 'idle' ||
    state.tag === 'error' ||
    state.tag === 'thinking' ||
    state.tag === 'listening'
  );
}
