import { Layer } from 'effect';
import { Atom } from 'effect/reactivity';
import { CoreLive } from '@/core/runtime';
import { SystemPermissionsService } from '../services/system-permissions-service';

export const runtime = Atom.runtime(SystemPermissionsService.layer.pipe(Layer.provide(CoreLive)));
