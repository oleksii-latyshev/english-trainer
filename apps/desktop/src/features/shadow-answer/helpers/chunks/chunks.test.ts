import { describe, expect, test } from 'bun:test';
import { shadowChunks } from './index';

function sizes(text: string): number[] {
  return shadowChunks(text).map((chunk) => chunk.split(' ').length);
}

describe('shadow chunks', () => {
  test('a short sentence is one chunk', () => {
    expect(shadowChunks('I have worked there for two years.')).toEqual([
      'I have worked there for two years.',
    ]);
  });

  test('a clause starting with a linking word begins a new chunk', () => {
    expect(shadowChunks('I shortlisted a few tools and chose it last spring.')).toEqual([
      'I shortlisted a few tools',
      'and chose it last spring.',
    ]);
  });

  test('punctuation ends a chunk', () => {
    expect(shadowChunks('Our team moved the board to Kanban. It works well now.')).toEqual([
      'Our team moved the board to Kanban.',
      'It works well now.',
    ]);
  });

  test('a fragment under three words joins the neighbour it fits with', () => {
    expect(shadowChunks('Honestly, I think it works well.')).toEqual([
      'Honestly, I think it works well.',
    ]);
    expect(shadowChunks('Last spring, our team moved the whole board to Kanban.')).toEqual([
      'Last spring, our team moved',
      'the whole board to Kanban.',
    ]);
  });

  test('a long clause is split evenly into chunks of at most eight words', () => {
    expect(
      sizes(
        'we spent the first two weeks of the quarter moving every single ticket into the new tracker',
      ),
    ).toEqual([6, 6, 5]);
  });

  test('every chunk of a real answer has three to eight words and keeps every word in order', () => {
    const answer =
      'I have been leading the migration since March, which was harder than we expected because the old system had no tests, so we wrote them first. Done.';
    const chunks = shadowChunks(answer);
    expect(chunks.join(' ')).toBe(answer);
    expect(sizes(answer).every((size) => size >= 3 && size <= 8)).toBe(true);
  });

  test('text under three words stays one chunk and empty text has none', () => {
    expect(shadowChunks('Yes, sure.')).toEqual(['Yes, sure.']);
    expect(shadowChunks('   ')).toEqual([]);
  });
});
