import { Effect } from 'effect';
import { ClaudeLoginService } from '../services/claude-login-service';
import { runtime } from './runtime';

export const claudeLoginAtom = runtime.atom(
  Effect.gen(function* () {
    const service = yield* ClaudeLoginService;
    return yield* service.check;
  }),
);
