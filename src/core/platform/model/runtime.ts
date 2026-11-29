import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { PlatformService } from '../services/platform-service';

export const runtime = Atom.runtime(PlatformService.layer.pipe(Layer.provide(CoreLive)));
