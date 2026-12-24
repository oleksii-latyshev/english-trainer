import { GitPullRequest, ListChecks, Mail, MessageSquare, TriangleAlert } from 'lucide-react';
import type { ComponentType } from 'react';
import type { WorkKind } from '@/core/ipc';

type KindInfo = {
  readonly kind: WorkKind;
  readonly name: string;
  readonly line: string;
  readonly tone: 'sky' | 'green' | 'red' | 'grey';
  readonly icon: ComponentType<{ size?: number; strokeWidth?: number }>;
};

export const KINDS: readonly KindInfo[] = [
  {
    kind: 'slack_reply',
    name: 'Slack reply',
    line: 'Answer a teammate or a manager in a thread',
    tone: 'sky',
    icon: MessageSquare,
  },
  {
    kind: 'pr_review',
    name: 'PR review comment',
    line: 'Ask for a change without sounding harsh',
    tone: 'grey',
    icon: GitPullRequest,
  },
  {
    kind: 'incident_update',
    name: 'Incident update',
    line: 'Say what broke, who is affected and what is next',
    tone: 'red',
    icon: TriangleAlert,
  },
  {
    kind: 'client_email',
    name: 'Email to a client',
    line: 'Polite, clear, with one ask',
    tone: 'green',
    icon: Mail,
  },
  {
    kind: 'standup',
    name: 'Written standup',
    line: 'Yesterday, today, blockers, in a few lines',
    tone: 'grey',
    icon: ListChecks,
  },
];

export function kindName(kind: WorkKind): string {
  return KINDS.find((entry) => entry.kind === kind)?.name ?? 'Write for work';
}
