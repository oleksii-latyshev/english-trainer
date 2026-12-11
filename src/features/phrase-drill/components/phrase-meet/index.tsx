import type { PhraseMaterial } from '@/core/phrase-drill';
import { Button } from '@/shared/ui/button';
import { Chip } from '@/shared/ui/chip';
import {
  MEMORY_NOTE,
  materialSourceLabel,
  meetLabel,
  sourceNoteLine,
} from '../../helpers/phrase-copy';
import { HearButton } from '../hear-button';
import { MarkedPhrase } from '../marked-phrase';

type Props = {
  material: PhraseMaterial;
  isLast: boolean;
  isSaving: boolean;
  onNext: () => void;
};

function Fact({ title, text }: { title: string; text: string | null }) {
  if (text === null || text === '') return null;
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-1">
      <span className="text-caption text-muted font-semibold">{title}</span>
      <p className="text-body leading-copy m-0" data-word-lookup>
        {text}
      </p>
    </div>
  );
}

function Better({ material }: { material: PhraseMaterial }) {
  if (material.better === null) return null;
  return (
    <div className="border-line bg-surface-2 rounded-control flex flex-col gap-1.5 border px-4 py-3">
      <span className="text-caption text-muted font-semibold">Your sentence, better</span>
      {material.said && (
        <s className="text-warn-text" data-word-lookup>
          {material.said}
        </s>
      )}
      <div className="flex items-center gap-3">
        <span className="flex-1">
          <MarkedPhrase forms={material.forms} text={material.better} />
        </span>
        <HearButton label="Hear your sentence, better" text={material.better} />
      </div>
    </div>
  );
}

export function PhraseMeet({ material, isLast, isSaving, onNext }: Props) {
  const note = sourceNoteLine(material);
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <Chip tone="sky">{materialSourceLabel(material)}</Chip>
        {note && <span className="text-caption text-muted">{note}</span>}
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <h2 className="text-ok m-0 text-3xl font-bold">{material.phrase}</h2>
        <HearButton label="Hear it" showLabel text={material.phrase} />
        {material.pattern && (
          <span className="border-quiet-line bg-quiet text-caption rounded-full border px-3 py-1 font-mono">
            {material.pattern}
          </span>
        )}
      </div>
      <div className="flex flex-wrap gap-4">
        <Fact text={material.meaning} title="What it means" />
        <Fact text={material.when} title="Use it when" />
        <Fact text={material.not_when} title="Not when" />
      </div>
      <Better material={material} />
      {material.collocations.length > 0 && (
        <>
          <span className="text-caption text-muted font-semibold">Often goes with</span>
          <ul className="m-0 flex list-none flex-wrap gap-2 p-0">
            {material.collocations.map((collocation) => (
              <li key={collocation}>
                <Chip size="md">{collocation}</Chip>
              </li>
            ))}
          </ul>
        </>
      )}
      {material.examples.length > 0 && (
        <>
          <span className="text-caption text-muted font-semibold">At work</span>
          <ul className="m-0 flex list-none flex-col gap-2 p-0">
            {material.examples.map((example) => (
              <li
                className="border-line bg-surface-2 flex items-center gap-3 rounded-xl border px-4 py-2.5"
                key={example}
              >
                <span className="flex-1">
                  <MarkedPhrase forms={material.forms} text={example} />
                </span>
                <HearButton label="Hear this sentence" text={example} />
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="mt-auto flex items-center justify-between gap-4">
        <span className="text-caption text-muted">{MEMORY_NOTE}</span>
        <Button onClick={onNext} pending={isSaving} tone="primary">
          {meetLabel(isLast)}
        </Button>
      </div>
    </>
  );
}
