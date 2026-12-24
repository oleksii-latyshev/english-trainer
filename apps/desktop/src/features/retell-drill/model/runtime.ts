import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { RetellService } from '../services/retell-service';

export const runtime = Atom.runtime(RetellService.layer.pipe(Layer.provide(CoreLive)));
