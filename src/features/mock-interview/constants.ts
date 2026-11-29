import type { InterviewKind } from './types';

export const INTERVIEW_KINDS: readonly { readonly id: InterviewKind; readonly label: string }[] = [
  { id: 'hr', label: 'HR' },
  { id: 'behavioural', label: 'Behavioural' },
  { id: 'technical', label: 'Technical' },
];
