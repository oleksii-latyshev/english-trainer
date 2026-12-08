import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { PhraseDrillService } from '../services/phrase-drill-service';

export const runtime = Atom.runtime(PhraseDrillService.layer.pipe(Layer.provide(CoreLive)));
