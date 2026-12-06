import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { CheckInService } from '../services/check-in-service';

export const runtime = Atom.runtime(CheckInService.layer.pipe(Layer.provide(CoreLive)));
