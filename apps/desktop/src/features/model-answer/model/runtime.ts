import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { ModelAnswerService } from '../services/model-answer-service';

export const runtime = Atom.runtime(ModelAnswerService.layer.pipe(Layer.provide(CoreLive)));
