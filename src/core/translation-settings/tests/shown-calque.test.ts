import { expect, it } from 'bun:test';
import { shownCalque } from '../model/use-shown-calque';

const calque = { phrase: 'когда речь идёт о', language: 'ru' };

it('names the native language of a calque the learner speaks', () => {
  expect(shownCalque(calque, 'ru')).toEqual({
    phrase: 'когда речь идёт о',
    language: 'ru',
    languageName: 'Russian',
  });
});

it('hides the calque when the native language is unknown, another one or there is no calque', () => {
  expect(shownCalque(calque, null)).toBeNull();
  expect(shownCalque(calque, 'de')).toBeNull();
  expect(shownCalque(null, 'ru')).toBeNull();
});
