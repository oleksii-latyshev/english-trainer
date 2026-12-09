import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { WordCaptureService } from '../services/word-capture-service';

export const runtime = Atom.runtime(WordCaptureService.layer.pipe(Layer.provide(CoreLive)));
