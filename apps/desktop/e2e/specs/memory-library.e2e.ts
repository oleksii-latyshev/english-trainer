import { dictionaryMemory, figureOutEvidence, libraryMemory } from '../data/library';
import { expect, test } from '../fixtures';

test('Memory lists phrases with their status and next review', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await expect(memory.row('figure out')).toContainText('Improving');
  await expect(memory.row('figure out')).toContainText('Today');
  await expect(memory.row('stale data')).toContainText('In 12 days');
  await expect(memory.row('the most part of')).toHaveCount(0);
});

test('the status summary counts everything that is not archived', async ({
  app,
  memory,
  tauri,
}) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await expect(memory.statusSummary).toContainText('2 items');
  await expect(memory.statusSummary).toContainText('Improving 1');
  await expect(memory.statusSummary).toContainText('Stable 1');
  await expect(memory.statusSummary).toContainText('Learning 0');
});

test('an opened phrase shows what the learner said on their own', async ({
  app,
  memory,
  tauri,
}) => {
  tauri.memory.withLibrary(libraryMemory, [figureOutEvidence]);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('figure out');

  await expect(memory.evidenceFor('On your own')).toBeVisible();
  await expect(memory.evidenceFor('we still need to figure out why the keys expire')).toBeVisible();
  expect(await tauri.calls('get_memory_usage_evidence')).toHaveLength(1);
});

test('an opened phrase shows its kind', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('figure out');
  await expect(memory.fact('Phrasal verb')).toBeVisible();
});

test('evidence tells use on your own from use with help and hides uncertain ones', async ({
  app,
  memory,
  tauri,
}) => {
  tauri.memory.withLibrary(libraryMemory, [figureOutEvidence]);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('figure out');

  await expect(memory.evidenceFor('On your own')).toHaveCount(1);
  await expect(memory.evidenceFor('With help')).toHaveCount(1);
  await expect(memory.evidenceFor('I will figure out it tomorrow')).toBeVisible();
  await expect(memory.evidenceFor('maybe I can figure something')).toHaveCount(0);
  await expect(memory.evidenceFor('Slipped back')).toHaveCount(0);
  await expect(memory.whereMet('Conversation “Daily stand-up”')).toBeVisible();
  await expect(memory.fact('1')).toBeVisible();
});

test('an archived item has no Say it now', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('stale data');
  await expect(memory.sayItNowButton).toBeVisible();
  await memory.archiveButton('stale data').click();
  await memory.showArchived.click();
  await memory.open('stale data');
  await expect(memory.sayItNowButton).toHaveCount(0);
});

test('archiving hides an item until archived ones are shown', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('stale data');
  await memory.archiveButton('stale data').click();

  await expect(app.text('Archived. Saving it again brings it back.')).toBeVisible();
  await expect(memory.row('stale data')).toHaveCount(0);
  expect(await tauri.calls('archive_learning_item')).toEqual([
    expect.objectContaining({ args: { item_type: 'phrase', item_id: 12 } }),
  ]);

  await memory.showArchived.click();
  await expect(memory.row('stale data')).toContainText('Archived');
});

test('deleting asks first and removes the item and its history', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();
  await memory.open('stale data');

  await memory.deleteButton('stale data').click();
  await memory.cancelDeleteButton.click();
  await expect(memory.row('stale data')).toBeVisible();
  expect(await tauri.calls('delete_phrase_card')).toEqual([]);

  await memory.deleteButton('stale data').click();
  await memory.confirmDeleteButton.click();
  await expect(app.text('Removed from Memory')).toBeVisible();
  await expect(memory.row('stale data')).toHaveCount(0);
  expect(await tauri.calls('delete_phrase_card')).toEqual([
    expect.objectContaining({ args: { phrase_id: 12 } }),
  ]);
});

test('search narrows the list and says when nothing matches', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await memory.search.fill('stale');
  await expect(memory.row('stale data')).toBeVisible();
  await expect(memory.row('figure out')).toHaveCount(0);

  await memory.search.fill('zzz');
  await expect(app.text('Nothing matches “zzz”')).toBeVisible();
});

test('a failed read offers a retry that shows Memory', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(libraryMemory).failingFirstRead();
  await app.open();
  await app.sidebar.openMemory();

  await expect(memory.loadFailure).toBeVisible();
  await memory.retryButton.click();
  await expect(memory.row('figure out')).toBeVisible();
});

test('the dictionary groups phrases by day, newest first, with the lesson of that day', async ({
  app,
  memory,
  tauri,
}) => {
  tauri.memory.withLibrary(dictionaryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await expect(memory.dayHeadings).toHaveCount(3);
  await expect(memory.dayHeadings.nth(0)).toHaveText('Today');
  await expect(memory.dayHeadings.nth(1)).toHaveText('Yesterday · Lesson · 2 phrases of the day');
  await expect(memory.row('keep track of')).toContainText('следить за');
  await expect(memory.row('keep track of')).toContainText('Phrase of the day');
  await expect(memory.row('trade-off')).toContainText('Other app');

  await memory.open('keep track of');
  await expect(memory.fact('to follow something so you always know how it is going')).toBeVisible();
  await expect(memory.whereMet('Lesson of the day, Yesterday')).toBeVisible();
});

test('filter chips split phrases of the day, saved words and what is due', async ({
  app,
  memory,
  tauri,
}) => {
  tauri.memory.withLibrary(dictionaryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await memory.filter('Phrases of the day').click();
  await expect(memory.row('keep track of')).toBeVisible();
  await expect(memory.row('sort out')).toBeVisible();
  await expect(memory.row('trade-off')).toHaveCount(0);

  await memory.filter('Saved by me').click();
  await expect(memory.row('trade-off')).toBeVisible();
  await expect(memory.row('figure out')).toBeVisible();
  await expect(memory.row('keep track of')).toHaveCount(0);

  await memory.filter('Due today').click();
  await expect(memory.row('keep track of')).toBeVisible();
  await expect(memory.row('figure out')).toHaveCount(0);
});

test('a word in the native language finds the phrase', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(dictionaryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await memory.search.fill('компромисс');
  await expect(memory.row('trade-off')).toBeVisible();
  await expect(memory.row('keep track of')).toHaveCount(0);
});

test('Due first drops the day groups and sorts by next review', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(dictionaryMemory);
  await app.open();
  await app.sidebar.openMemory();

  await memory.sortBy('Due first').click();
  await expect(memory.dayHeadings).toHaveCount(0);
  await expect(memory.dueFirstRows.first()).toContainText('keep track of');
  await expect(memory.dueFirstRows.last()).toContainText('figure out');
});

test('a translation that arrives after opening shows up', async ({ app, memory, tauri }) => {
  tauri.memory.withLibrary(dictionaryMemory);
  await app.open();
  await app.sidebar.openMemory();
  await expect(memory.row('figure out')).toBeVisible();

  await tauri.memory.landTranslation(35, { native_language: 'ru', translation: 'выяснить' });
  await expect(memory.row('figure out')).toContainText('выяснить');
});
