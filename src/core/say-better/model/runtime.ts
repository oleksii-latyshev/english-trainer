import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { SayBetterService } from '../services/say-better-service';

export const runtime = Atom.runtime(SayBetterService.layer.pipe(Layer.provide(CoreLive)));
