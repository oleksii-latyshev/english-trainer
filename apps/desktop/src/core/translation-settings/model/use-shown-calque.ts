import { useAtomValue } from '@effect/atom-react';
import { Option } from 'effect';
import { AsyncResult } from 'effect/reactivity';
import type { CalqueSource } from '@/core/ipc';
import { TRANSLATION_LANGUAGES } from '../helpers/translation-languages';
import { nativeLanguageAtom } from './atoms';

export type ShownCalque = {
  phrase: string;
  language: string;
  languageName: string;
};

export function shownCalque(
  calque: CalqueSource | null,
  nativeLanguage: string | null,
): ShownCalque | null {
  const language = TRANSLATION_LANGUAGES.find((entry) => entry.value === nativeLanguage);
  if (calque === null || language === undefined || calque.language !== language.value) {
    return null;
  }
  return { phrase: calque.phrase, language: calque.language, languageName: language.label };
}

export function useShownCalque(calque: CalqueSource | null): ShownCalque | null {
  const nativeLanguage = useAtomValue(nativeLanguageAtom);
  return shownCalque(calque, Option.getOrNull(AsyncResult.value(nativeLanguage)));
}
