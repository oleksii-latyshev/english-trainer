import type { PracticeDialogue } from '@/core/ipc/bindings/PracticeDialogue';
import type { PracticeSession } from '@/core/ipc/bindings/PracticeSession';

type RolePlayBrief = NonNullable<PracticeSession['role_play']>;
type RolePlayDebrief = NonNullable<PracticeDialogue['role_play']>;

export const estimateBrief: RolePlayBrief = {
  title: 'Push back on an estimate',
  eva_role: 'a product manager',
  situation: 'Your product manager wants the feature in two weeks. You think it needs four.',
  goal: 'Agree on a realistic date and say what you can ship sooner.',
  points: ['Explain the risk', 'Offer a smaller scope', 'Agree on a date'],
};

export const estimateLines = [
  'We need the export feature in two weeks. Can you make that?',
  'I hear you. What exactly makes two weeks hard?',
  'That is fair. What could you ship earlier?',
  'Okay. What date can you commit to?',
] as const;

export const estimateClosingLine =
  'Good, four weeks with a first version in two. Thanks, that helps me plan.';

export const missedPhrase = 'I can commit to the first version by Friday';

export const estimateDebrief: RolePlayDebrief = {
  title: estimateBrief.title,
  goal: estimateBrief.goal,
  status: 'not_reached',
  points: [
    { label: 'Explain the risk', is_met: true, phrases: [] },
    { label: 'Offer a smaller scope', is_met: true, phrases: [] },
    { label: 'Agree on a date', is_met: false, phrases: [missedPhrase, 'Let us settle on a date'] },
  ],
};
