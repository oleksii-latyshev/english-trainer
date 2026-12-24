import { useAtomValue } from '@effect/atom-react';
import { Volume2 } from 'lucide-react';
import type { ReactNode } from 'react';
import { Button } from '@/shared/ui/button';
import { LiveTranscript } from '@/shared/ui/live-transcript';
import { Notice } from '@/shared/ui/notice';
import { lastCaptions, markWords } from '../../helpers/captions';
import { buildDialogueMessages, type DialogueMessage } from '../../helpers/dialogue-messages';
import { captionsShownAtom } from '../../model/atoms';
import { useDialogue, useReplay } from '../../model/use-dialogue';
import { HISTORY_FAILED_MESSAGE } from '../dialogue';
import { Thinking } from '../thinking';

type Props = {
  currentQuestion: string | undefined;
  correctedWords: string | null;
  liveText: string;
  isThinking: boolean;
  extra?: ReactNode;
};

const EVA_BUBBLE =
  'border-line bg-surface-2 text-eva-text backdrop-blur-glass flex max-w-140 flex-col gap-1 rounded-2xl rounded-tl-md border px-4.5 py-3 text-lg leading-copy';

function Marked({ text, words }: { text: string; words: string | null }) {
  const marked = markWords(text, words);
  if (marked === null) return text;
  return (
    <>
      {marked.before}
      <strong className="text-ok-text font-bold">{marked.match}</strong>
      {marked.after}
    </>
  );
}

type CaptionProps = {
  message: DialogueMessage;
  words: string | null;
  onReplay?: (text: string) => void;
};

function EvaCaption({ message, words, onReplay }: CaptionProps) {
  const fullText = message.question ? `${message.text} ${message.question}` : message.text;
  return (
    <article aria-label="Eva says" className="flex items-end gap-2 self-start">
      <div className={EVA_BUBBLE}>
        {message.text && (
          <p className="m-0">
            <Marked text={message.text} words={words} />
          </p>
        )}
        {message.question && (
          <p className="text-foreground m-0 font-semibold">
            <Marked text={message.question} words={words} />
          </p>
        )}
      </div>
      {onReplay && (
        <Button
          aria-label="Replay Eva's reply"
          iconOnly
          onClick={() => onReplay(fullText)}
          size="sm"
          tone="quiet"
        >
          <Volume2 aria-hidden="true" />
        </Button>
      )}
    </article>
  );
}

function LearnerCaption({ text }: { text: string }) {
  return (
    <article
      aria-label="You said"
      className="border-accent-line bg-accent-soft text-foreground leading-copy max-w-130 self-end rounded-2xl rounded-tr-md border px-4.5 py-3 text-lg wrap-anywhere"
    >
      {text}
    </article>
  );
}

export function Captions({ currentQuestion, correctedWords, liveText, isThinking, extra }: Props) {
  const { dialogue, hasFailed, pendingReply, retry } = useDialogue();
  const replay = useReplay();
  const isShown = useAtomValue(captionsShownAtom);
  const taken = (liveText === '' ? 0 : 1) + (extra ? 1 : 0);
  const captions = lastCaptions(
    buildDialogueMessages(dialogue, currentQuestion),
    pendingReply,
    taken,
  );
  const latestReply = [...captions].reverse().find((caption) => caption.sender === 'assistant');
  return (
    <div aria-label="Captions" className="flex w-full flex-col gap-3" role="log">
      {hasFailed && (
        <Notice
          className="rounded-control flex items-center justify-between gap-3 border"
          role="alert"
          tone="warn"
        >
          <span>{HISTORY_FAILED_MESSAGE}</span>
          <Button onClick={retry} size="sm" tone="secondary">
            Retry history
          </Button>
        </Notice>
      )}
      {isShown &&
        captions.map((caption) =>
          caption.sender === 'assistant' ? (
            <EvaCaption
              key={caption.id}
              message={caption}
              onReplay={
                caption === latestReply && caption.id !== 'msg-streaming' ? replay : undefined
              }
              words={caption === latestReply ? correctedWords : null}
            />
          ) : (
            <LearnerCaption key={caption.id} text={caption.text} />
          ),
        )}
      {extra}
      {isShown && <LiveTranscript className="max-w-130 self-end" text={liveText} />}
      {isShown && isThinking && pendingReply === undefined && <Thinking />}
    </div>
  );
}
