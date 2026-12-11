import { Layer } from 'effect';
import { KeyValueStore } from 'effect/persistence';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { LessonService } from '../services/lesson-service';

export const runtime = Atom.runtime(LessonService.layer.pipe(Layer.provide(CoreLive)));

export const lengthRuntime = Atom.runtime(KeyValueStore.layerStorage(() => window.localStorage));
