import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { NotionService } from '../services/notion-service';

export const runtime = Atom.runtime(NotionService.layer.pipe(Layer.provide(CoreLive)));
