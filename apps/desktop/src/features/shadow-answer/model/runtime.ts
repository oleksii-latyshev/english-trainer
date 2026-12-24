import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { ShadowAnswerService } from '../services/shadow-answer-service';

export const runtime = Atom.runtime(ShadowAnswerService.layer.pipe(Layer.provide(CoreLive)));
