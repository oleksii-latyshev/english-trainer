import {
  ActionRowBuilder,
  AttachmentBuilder,
  ButtonBuilder,
  ButtonStyle,
  EmbedBuilder,
  type MessageCreateOptions,
} from 'discord.js';
import { wordCard } from './card.ts';
import type { Written } from './material.ts';
import type { Item } from './study.ts';

export type Screen = Pick<MessageCreateOptions, 'content' | 'files' | 'embeds' | 'components'>;

const SKY = 0x6cc4ff;
const GREEN = 0x8be3a9;
const AMBER = 0xf5c26b;
const LETTERS = ['A', 'B', 'C'];

function buttons(...list: [id: string, label: string, style?: ButtonStyle][]) {
  return new ActionRowBuilder<ButtonBuilder>().addComponents(
    list.map(([id, label, style = ButtonStyle.Secondary]) =>
      new ButtonBuilder().setCustomId(id).setLabel(label).setStyle(style),
    ),
  );
}

export function question({ id, content }: Item): Screen {
  if (content.type === 'word') {
    return {
      content: '',
      files: [new AttachmentBuilder(wordCard(content.word, 'front'), { name: 'word.png' })],
      components: [buttons([`show:${id}`, 'Show meaning', ButtonStyle.Primary])],
    };
  }
  const { question: text, options } = content.choice;
  const list = options.map((option, index) => `**${LETTERS[index]}**  ${option}`).join('\n');
  return {
    embeds: [new EmbedBuilder().setColor(SKY).setTitle(text.slice(0, 250)).setDescription(list)],
    components: [
      buttons(
        ...options.map((_, index): [string, string, ButtonStyle] => [
          `pick:${id}:${index}`,
          LETTERS[index] ?? '?',
          ButtonStyle.Primary,
        ]),
      ),
    ],
  };
}

export function meaning({ id, content }: Item, next = ''): Screen {
  if (content.type !== 'word') return { content: '' };
  return {
    content: next && `See you ${next}.`,
    files: [new AttachmentBuilder(wordCard(content.word, 'back'), { name: 'word.png' })],
    components: next
      ? []
      : [buttons([`knew:${id}`, 'I knew it', ButtonStyle.Success], [`later:${id}`, 'Not yet'])],
  };
}

export function verdict({ content }: Item, picked: number, next: string): Screen {
  if (content.type !== 'choice') return { content: '' };
  const { question: text, options, right, why } = content.choice;
  const isRight = picked === right;
  const list = options.map((option, index) => {
    if (index === right) return `✅ **${option}**`;
    return index === picked ? `✖️ ~~${option}~~` : `▫️ ${option}`;
  });
  return {
    embeds: [
      new EmbedBuilder()
        .setColor(isRight ? GREEN : AMBER)
        .setTitle(text.slice(0, 250))
        .setDescription(`${list.join('\n')}\n\n${why}`)
        .setFooter({ text: `${isRight ? 'Right' : 'Almost'}. See you ${next}.` }),
    ],
    components: [],
  };
}

export function homeworkTask(task: string): Screen {
  return {
    embeds: [
      new EmbedBuilder()
        .setColor(SKY)
        .setTitle('Homework for tomorrow')
        .setDescription(task.slice(0, 1500))
        .setFooter({ text: 'Write your answer in this chat.' }),
    ],
  };
}

export function writtenReply({ reply, better, notes }: Written): Screen {
  if (!better || notes.length === 0) return { content: reply.slice(0, 1900) };
  const list = notes.map((note) => `~~${note.said}~~ → **${note.better}**\n${note.why}`);
  return {
    content: reply.slice(0, 1900),
    embeds: [
      new EmbedBuilder()
        .setColor(GREEN)
        .setTitle('A little better')
        .setDescription(`${better.slice(0, 1500)}\n\n${list.join('\n\n').slice(0, 2000)}`),
    ],
  };
}
