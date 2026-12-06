import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { WorkWritingService } from '../services/work-writing-service';

export const runtime = Atom.runtime(WorkWritingService.layer.pipe(Layer.provide(CoreLive)));
