import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { LessonService } from '../services/lesson-service';

export const runtime = Atom.runtime(LessonService.layer.pipe(Layer.provide(CoreLive)));
