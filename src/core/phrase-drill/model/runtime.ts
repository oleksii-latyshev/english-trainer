import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { DailyPhrasesService } from '../services/daily-phrases-service';
import { PhraseDrillService } from '../services/phrase-drill-service';

export const runtime = Atom.runtime(
  Layer.mergeAll(PhraseDrillService.layer, DailyPhrasesService.layer).pipe(Layer.provide(CoreLive)),
);
