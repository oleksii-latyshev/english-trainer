import { Schema } from 'effect';
import type { ClaudeLogin } from '../bindings/ClaudeLogin';
import type { LoginState } from '../bindings/LoginState';
import { bindingSchema } from './binding-schema';

const LoginStateSchema = bindingSchema<LoginState>()(
  Schema.Literals([
    'signed_in',
    'expires_soon',
    'expired',
    'signed_out',
    'not_installed',
    'unknown',
  ]),
);

export const ClaudeLoginSchema = bindingSchema<ClaudeLogin>()(
  Schema.Struct({
    state: LoginStateSchema,
    days_left: Schema.NullOr(Schema.Number),
  }),
);
