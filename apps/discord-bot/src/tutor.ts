import {
  type ChatLine,
  choiceFromNote,
  describeWord,
  prepareMaterial,
  readWriting,
} from './material.ts';
import { homeworkTask, meaning, question, type Screen, verdict, writtenReply } from './screens.ts';
import {
  addItems,
  changeStudy,
  dayAfter,
  findItem,
  findWord,
  loadStudy,
  nextItem,
  rememberWriting,
  settle,
  startDue,
  startMaterial,
} from './study.ts';
import type { Talk } from './talk.ts';

export type Post = (screen: Screen) => Promise<unknown>;

const MIN_WORDS = 20;
const DAILY_HOUR = Number(process.env.DAILY_HOUR || 10);

const CHAT_LINES = 12;

export class Tutor {
  #chat: ChatLine[] = [];
  #post: Post;

  constructor(post: Post) {
    this.#post = post;
  }

  async afterTalk(talk: Talk) {
    const words = talk.lines
      .filter((line) => line.who === 'learner')
      .flatMap((line) => line.text.trim().split(/\s+/));
    if (words.length < MIN_WORDS) return;
    const material = await prepareMaterial(talk);
    startMaterial(material);
    const count = material.words.length + material.choices.length;
    if (count > 0) await this.#post({ content: `From our talk: ${count} small things.` });
    await this.#next();
  }

  async practice() {
    const count = startDue();
    if (count === 0) await this.#post({ content: 'Nothing to repeat today. Come and talk to me!' });
    else await this.#next();
  }

  async card(text: string, description = '') {
    const word = description
      ? { word: text, kind: 'word', translation: '', meaning: description, example: '' }
      : (findWord(text) ?? (await describeWord(text)));
    const [id] = addItems([{ type: 'word', word }]);
    if (id === undefined) return;
    changeStudy({ queue: [id, ...loadStudy().queue.filter((other) => other !== id)] });
    await this.#next();
  }

  async press(button: string, update: Post) {
    const [action, id = '', option = ''] = button.split(':');
    const item = findItem(Number(id));
    if (!item) return await update({ components: [] });
    if (action === 'show') return await update(meaning(item));
    const isRight =
      action === 'knew' ||
      (item.content.type === 'choice' && Number(option) === item.content.choice.right);
    const next = settle(item.id, isRight);
    if (!next) return await update({ components: [] });
    await update(action === 'pick' ? verdict(item, Number(option), next) : meaning(item, next));
    await this.#next();
  }

  async read(text: string, answer: Post) {
    const written = await readWriting(text, loadStudy().homework, this.#chat);
    this.#chat = [
      ...this.#chat,
      { role: 'user' as const, parts: [{ text: text.slice(0, 1000) }] },
      { role: 'model' as const, parts: [{ text: written.reply }] },
    ].slice(-CHAT_LINES);
    await answer(writtenReply(written));
    if (written.notes.length === 0) return;
    rememberWriting(written.notes);
    const ids = addItems(
      written.notes.map((note) => ({ type: 'choice' as const, choice: choiceFromNote(note) })),
    );
    const tomorrow = dayAfter(1);
    changeStudy({
      items: loadStudy().items.map((item) =>
        ids.includes(item.id) ? { ...item, due: tomorrow } : item,
      ),
    });
  }

  async daily(now = new Date()) {
    const today = dayAfter(0, now);
    const { lastDaily, homework, items } = loadStudy();
    if (lastDaily === today || now.getHours() < DAILY_HOUR) return;
    changeStudy({ lastDaily: today });
    const due = items.filter((item) => item.due <= today).length;
    if (due === 0) return;
    await this.#post({
      content: homework
        ? `Good to see you! A few things to repeat, and your homework is still here: ${homework}`
        : 'Good to see you! A few things to repeat.',
    });
    await this.practice();
  }

  async #next() {
    const item = nextItem();
    if (item) {
      await this.#post(question(item));
      return;
    }
    const { homework } = loadStudy();
    await this.#post(homework ? homeworkTask(homework) : { content: 'Done for today. Well done!' });
  }
}
