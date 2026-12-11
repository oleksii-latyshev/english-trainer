import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { ClaudeLoginService } from '../services/claude-login-service';

export const runtime = Atom.runtime(ClaudeLoginService.layer.pipe(Layer.provide(CoreLive)));
