import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { ProgressService } from '../services/progress-service';

export const runtime = Atom.runtime(ProgressService.layer.pipe(Layer.provide(CoreLive)));
