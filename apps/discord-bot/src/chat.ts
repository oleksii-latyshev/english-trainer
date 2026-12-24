import {
  type Client,
  Events,
  type Interaction,
  type Message,
  type MessageCreateOptions,
  MessageFlags,
  SlashCommandBuilder,
} from 'discord.js';
import type { Screen } from './screens.ts';
import { changeStudy, loadStudy } from './study.ts';
import { Tutor } from './tutor.ts';

const DAILY_CHECK_MS = 5 * 60_000;
const COMMANDS = [
  new SlashCommandBuilder().setName('practice').setDescription('Repeat what is due today'),
  new SlashCommandBuilder()
    .setName('card')
    .setDescription('Make a word card')
    .addStringOption((option) =>
      option.setName('word').setDescription('In English or Russian').setRequired(true),
    )
    .addStringOption((option) =>
      option.setName('description').setDescription('Your own meaning or sentence; no AI then'),
    ),
];

function fresh(screen: Screen) {
  return { content: '', embeds: [], components: [], files: [], attachments: [], ...screen };
}

export class Chat {
  readonly tutor: Tutor;
  #client: Client;
  #ownerId: string;
  #queue = Promise.resolve();

  constructor(client: Client, ownerId: string) {
    this.#client = client;
    this.#ownerId = ownerId;
    this.tutor = new Tutor((screen) => this.#post(screen));
    client.on(Events.InteractionCreate, (event) => this.run(() => this.#act(event)));
    client.on(Events.MessageCreate, (message) => this.run(() => this.#read(message)));
    this.run(async () => {
      for (const guild of client.guilds.cache.values()) await guild.commands.set(COMMANDS);
    });
    setInterval(() => this.run(() => this.tutor.daily()), DAILY_CHECK_MS);
    this.run(() => this.tutor.daily());
  }

  run(action: () => Promise<unknown>) {
    this.#queue = this.#queue.then(action).then(
      () => undefined,
      (error) => console.warn('Chat:', error),
    );
  }

  async #post(screen: MessageCreateOptions) {
    const { channelId } = loadStudy();
    try {
      const channel = await this.#client.channels.fetch(channelId);
      if (channel?.isSendable()) return await channel.send(screen);
    } catch (error) {
      console.warn('Could not write to the channel, using direct messages:', String(error));
    }
    return await (await this.#client.users.fetch(this.#ownerId)).send(screen);
  }

  async #act(event: Interaction) {
    if (!event.isRepliable()) return;
    if (event.user.id !== this.#ownerId) {
      await event.reply({ content: 'I only work with my owner.', flags: MessageFlags.Ephemeral });
      return;
    }
    if (event.isButton()) {
      await event.deferUpdate();
      await this.tutor.press(event.customId, (screen) => event.editReply(fresh(screen)));
    }
    if (!event.isChatInputCommand()) return;
    await event.deferReply({ flags: MessageFlags.Ephemeral });
    if (event.channelId) changeStudy({ channelId: event.channelId });
    try {
      if (event.commandName === 'practice') await this.tutor.practice();
      if (event.commandName === 'card')
        await this.tutor.card(
          event.options.getString('word', true),
          event.options.getString('description') ?? '',
        );
      await event.deleteReply();
    } catch (error) {
      console.warn('Command:', error);
      await event.editReply('That did not work. Try again in a minute.');
    }
  }

  async #read(message: Message) {
    const isForEva = message.channel.isDMBased() || message.channelId === loadStudy().channelId;
    if (message.author.id !== this.#ownerId || !isForEva || !message.content.trim()) return;
    try {
      if (message.channel.isSendable()) await message.channel.sendTyping();
      await this.tutor.read(message.content, (screen) => message.reply(screen));
    } catch (error) {
      console.warn('Could not read the message:', error);
      await message.reply('I could not read that now. Please send it again in a minute.');
    }
  }
}
