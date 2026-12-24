import assert from 'node:assert/strict';
import { mkdtempSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { AttachmentBuilder } from 'discord.js';
import type { Screen } from './screens.ts';

process.env.FRIEND_DATA = mkdtempSync(join(tmpdir(), 'discord-bot-'));
process.env.GEMINI_API_URL = 'http://localhost:4186';
process.env.GEMINI_API_KEY = 'fake';
const { Talk } = await import('./talk.ts');
const { Tutor } = await import('./tutor.ts');
const { changeStudy, dayAfter, loadStudy, practiceForTalk } = await import('./study.ts');

const word = {
  word: 'likewise',
  kind: 'word',
  translation: 'мне тоже',
  meaning: 'You feel the same.',
  example: 'Nice to meet you! Likewise.',
};
let answer: object = {
  words: [word],
  choices: [
    { question: 'I ___ home.', options: ['went', 'have went', 'gone'], right: 0, why: 'Past.' },
    { question: 'Broken ___', options: ['same', 'same', 'other'], right: 0, why: '' },
  ],
  homework: 'Write two sentences about your weekend.',
};
let isDown = false;
let lastRequest = '';
const api = createServer(async (request, response) => {
  lastRequest = '';
  for await (const part of request) lastRequest += part;
  response.statusCode = isDown ? 500 : 200;
  response.end(
    JSON.stringify({ candidates: [{ content: { parts: [{ text: JSON.stringify(answer) }] } }] }),
  );
}).listen(4186);

const posts: Screen[] = [];
const tutor = new Tutor(async (screen) => posts.push(screen));
const json = (screen?: Screen) =>
  JSON.stringify([screen?.content, screen?.embeds, screen?.components]);
const buttonsOf = (screen?: Screen) =>
  [...json(screen).matchAll(/"custom_id":"([^"]+)"/g)].map((match) => match[1] ?? '');
const press = async (button: string) => {
  let shown: Screen = {};
  await tutor.press(button, async (screen) => {
    shown = screen;
  });
  return shown;
};

const talk = new Talk('friend');
talk.add('learner', 'word '.repeat(30));
talk.note({ said: 'I have went', better: 'I went', why: 'Finished time.' });
await tutor.afterTalk(talk);
assert.equal(posts.length, 2, 'an introduction and the first card');
const file = posts[1]?.files?.[0] as AttachmentBuilder | undefined;
assert.ok(file);
const picture = file.attachment as Buffer;
assert.equal(picture.subarray(1, 4).toString(), 'PNG');
const [show = ''] = buttonsOf(posts[1]);
const [knew = ''] = buttonsOf(await press(show));
assert.match((await press(knew)).content ?? '', /tomorrow/);
assert.match(json(posts[2]), /I ___ home/);
assert.equal(posts.length, 3, 'a choice with repeated options is dropped');
const before = posts.length;
await press(knew);
assert.equal(posts.length, before, 'a second press changes nothing');
const wrong = await press(buttonsOf(posts[2])[1] ?? '');
assert.match(json(wrong), /Almost/);
assert.match(json(posts[3]), /weekend/, 'homework comes last');
assert.equal(loadStudy().items[1]?.due, dayAfter(1));

answer = {
  reply: 'Sounds fun!',
  better: 'I went to the park.',
  notes: [{ said: 'I goed', better: 'I went', why: 'Irregular verb.' }],
};
await tutor.read('I goed to the park.', async (screen) => posts.push(screen));
assert.match(json(posts.at(-1)), /I went to the park/);
assert.deepEqual(practiceForTalk().wordsToUse, ['likewise']);
assert.equal(practiceForTalk().writtenMistakes.length, 1);
assert.equal(loadStudy().items.at(-1)?.due, dayAfter(1), 'the mistake comes back tomorrow');

const count = posts.length;
const at = (days: number, hour: number) => {
  const day = new Date();
  return new Date(day.getFullYear(), day.getMonth(), day.getDate() + days, hour);
};
await tutor.daily(at(0, 3));
assert.equal(posts.length, count, 'nothing at night');
await tutor.read('And then I slept.', async (screen) => posts.push(screen));
assert.match(
  lastRequest,
  /I goed to the park[\s\S]*Sounds fun[\s\S]*And then I slept/,
  'the chat is remembered',
);
const afterChat = posts.length;
changeStudy({ items: loadStudy().items.map((item) => ({ ...item, due: dayAfter(-1) })) });
await tutor.daily(at(0, 12));
assert.equal(posts.length, afterChat + 2, 'the daily practice starts');
await tutor.daily(at(0, 13));
assert.equal(posts.length, afterChat + 2, 'once a day');

isDown = true;
await tutor.card('deadline', 'The last day to finish something.');
assert.equal(posts.at(-1)?.files?.length, 1, 'a card with your own text needs no AI');
await tutor.card('Likewise');
assert.equal(posts.at(-1)?.files?.length, 1, 'a known word needs no AI');
await tutor.afterTalk(talk);
assert.match(json(posts.at(-1)), /Which one is right/, 'works from the notes without AI');
api.close();
console.warn('All tutor checks passed');
