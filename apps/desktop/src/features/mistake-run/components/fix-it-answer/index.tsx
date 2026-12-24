import type { ReactNode } from 'react';
import type { InputKind, SelfFixPrompt } from '@/core/mistakes';
import { Button } from '@/shared/ui/button';
import { HintPill } from '@/shared/ui/hint-pill';
import { MarkedSentence } from '@/shared/ui/marked-sentence';
import { FixAnswer } from '../fix-answer';

type Props = {
  prompt: SelfFixPrompt;
  draftKey: string;
  isSaving: boolean;
  onSubmit: (answer: string, input: InputKind) => void;
  onShow: () => void;
  speech: ReactNode;
};

export function FixItAnswer({ prompt, draftKey, isSaving, onSubmit, onShow, speech }: Props) {
  return (
    <div className="flex w-full max-w-xl flex-col items-center gap-4">
      <div className="flex w-full flex-col items-start gap-2 text-left">
        <MarkedSentence
          after={prompt.context?.after}
          before={prompt.context?.before}
          words={prompt.said_words}
        />
        <HintPill label={prompt.hint_label} line={prompt.hint_line} />
      </div>
      <FixAnswer
        draftKey={draftKey}
        extra={
          <Button disabled={isSaving} onClick={onShow} tone="quiet">
            Show me
          </Button>
        }
        isSaving={isSaving}
        onSubmit={onSubmit}
        said={prompt.prefill}
        submitLabel="Check"
      />
      {speech}
    </div>
  );
}
