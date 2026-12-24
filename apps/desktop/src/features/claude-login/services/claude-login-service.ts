import { Context, Effect, Layer } from 'effect';
import { type ClaudeLogin, ClaudeLoginSchema, Ipc, invokeCommand } from '@/core/ipc';
import type { ClaudeLoginFailure } from '../types';

type ClaudeLoginServiceShape = {
  readonly check: Effect.Effect<ClaudeLogin, ClaudeLoginFailure>;
};

export class ClaudeLoginService extends Context.Service<
  ClaudeLoginService,
  ClaudeLoginServiceShape
>()('features/claude-login/ClaudeLoginService') {
  static readonly layer = Layer.effect(
    ClaudeLoginService,
    Effect.gen(function* () {
      const ipc = yield* Ipc;
      return { check: invokeCommand(ipc, 'get_claude_login', ClaudeLoginSchema) };
    }),
  );
}
