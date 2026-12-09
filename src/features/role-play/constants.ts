import type { RolePlayKind } from './types';

export const ROLE_PLAY_KINDS: readonly { readonly id: RolePlayKind; readonly label: string }[] = [
  { id: 'standup', label: 'Standup' },
  { id: 'architecture', label: 'Architecture' },
  { id: 'estimate', label: 'Estimate' },
  { id: 'incident', label: 'Incident' },
  { id: 'small_talk', label: 'Small talk' },
];
