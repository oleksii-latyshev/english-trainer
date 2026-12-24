import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { WordHelpService } from '../services/word-help-service';

export const runtime = Atom.runtime(WordHelpService.layer.pipe(Layer.provide(CoreLive)));
