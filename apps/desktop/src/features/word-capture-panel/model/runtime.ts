import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { WordCaptureService } from '@/core/word-capture';
import { LookupService } from '../services/lookup-service';

export const runtime = Atom.runtime(
  Layer.mergeAll(WordCaptureService.layer, LookupService.layer).pipe(Layer.provide(CoreLive)),
);
