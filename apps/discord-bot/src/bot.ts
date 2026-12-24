import {
  entersState,
  joinVoiceChannel,
  type VoiceConnection,
  VoiceConnectionStatus,
} from '@discordjs/voice';
import {
  Client,
  Events,
  GatewayIntentBits,
  Partials,
  Team,
  type VoiceBasedChannel,
} from 'discord.js';
import { Call } from './call.ts';
import { Chat } from './chat.ts';
import { saveTalk } from './memory.ts';
import { changeStudy } from './study.ts';
import { summary } from './summary.ts';
import type { Mode } from './talk.ts';

for (const name of ['DISCORD_TOKEN', 'GEMINI_API_KEY']) {
  if (!process.env[name]) {
    console.error(`${name} is empty in .env.local`);
    process.exit(1);
  }
}

type Talk = { channelId: string; connection: VoiceConnection; call?: Call };

const client = new Client({
  intents: [
    GatewayIntentBits.Guilds,
    GatewayIntentBits.GuildVoiceStates,
    GatewayIntentBits.GuildMessages,
    GatewayIntentBits.MessageContent,
    GatewayIntentBits.DirectMessages,
  ],
  partials: [Partials.Channel],
  allowedMentions: { parse: [] },
});
let ownerId = '';
let chat: Chat | undefined;
let talk: Talk | undefined;
let failedChannelId = '';
let queue = Promise.resolve();

function modeOf(channel: VoiceBasedChannel): Mode {
  return /lesson|teacher|урок|учител/i.test(channel.name) ? 'teacher' : 'friend';
}

function channelToJoin(): VoiceBasedChannel | undefined {
  for (const guild of client.guilds.cache.values()) {
    const channel = guild.voiceStates.cache.get(ownerId)?.channel;
    if (!channel) continue;
    const hasCompany = guild.voiceStates.cache.some(
      (state) =>
        state.channelId === channel.id && state.id !== ownerId && state.id !== client.user?.id,
    );
    return hasCompany ? undefined : channel;
  }
  failedChannelId = '';
  return undefined;
}

async function tellOwner(text: string) {
  try {
    await (await client.users.fetch(ownerId)).send(text);
  } catch (error) {
    console.warn('Could not send you a direct message:', String(error));
    console.warn(text);
  }
}

async function hangUp(problem = '') {
  if (!talk) return;
  const { connection, call } = talk;
  talk = undefined;
  call?.end();
  if (connection.state.status !== VoiceConnectionStatus.Destroyed) connection.destroy();
  if (problem) await tellOwner(`I had to leave: ${problem}`);
  if (!call || !call.talk.lines.some((line) => line.who === 'learner')) return;
  const { startedAt } = call.talk;
  console.warn(`Saved to ${saveTalk(call.talk)}`);
  await tellOwner(
    summary({
      minutes: Math.max(1, Math.round((Date.now() - startedAt) / 60_000)),
      spokenMinutes: Math.round(call.spokenMs / 60_000),
      lines: call.talk.lines,
      notes: call.talk.notes,
      liveProblem: call.liveProblem,
    }),
  );
  const finished = call.talk;
  chat?.run(async () => chat?.tutor.afterTalk(finished));
}

async function pickUp(channel: VoiceBasedChannel) {
  const connection = joinVoiceChannel({
    channelId: channel.id,
    guildId: channel.guild.id,
    adapterCreator: channel.guild.voiceAdapterCreator,
    selfDeaf: false,
  });
  const current: Talk = { channelId: channel.id, connection };
  talk = current;
  connection.on('error', (error) => console.warn('Discord voice:', error.message));
  try {
    await entersState(connection, VoiceConnectionStatus.Ready, 20_000);
  } catch {
    failedChannelId = channel.id;
    await hangUp('Discord did not open the voice connection.');
    return;
  }
  connection.on(VoiceConnectionStatus.Disconnected, async () => {
    try {
      await entersState(connection, VoiceConnectionStatus.Ready, 10_000);
    } catch {
      if (talk !== current) return;
      failedChannelId = channel.id;
      schedule(() => (talk === current ? hangUp() : Promise.resolve()));
    }
  });
  current.call = new Call(connection, ownerId, modeOf(channel), (reason) => {
    failedChannelId = channel.id;
    schedule(() => (talk === current ? hangUp(reason) : Promise.resolve()));
  });
  changeStudy({ channelId: channel.id });
  console.warn(`Talking in ${channel.name} as a ${modeOf(channel)}`);
}

function schedule(action: () => Promise<void>) {
  queue = queue.then(action).catch((error) => console.warn('Unexpected:', error));
}

async function follow() {
  const channel = channelToJoin();
  if (talk && talk.channelId !== channel?.id) await hangUp();
  if (!talk && channel && channel.id !== failedChannelId) await pickUp(channel);
}

async function getReady() {
  const owner = (await client.application?.fetch())?.owner;
  ownerId = (owner instanceof Team ? owner.ownerId : owner?.id) ?? '';
  console.warn(
    `Ready as ${client.user?.tag}. Join a voice channel alone and Eva comes in. A channel with "lesson" in its name gets the teacher.`,
  );
  chat = new Chat(client, ownerId);
  await follow();
}

client.once(Events.ClientReady, () => schedule(getReady));
client.on(Events.VoiceStateUpdate, () => {
  if (ownerId) schedule(follow);
});
client.on(Events.Error, (error) => console.warn('Discord:', error.message));

for (const signal of ['SIGINT', 'SIGTERM'] as const) {
  process.once(signal, () => {
    schedule(async () => {
      await hangUp();
      await client.destroy();
      process.exit(0);
    });
  });
}

try {
  await client.login(process.env.DISCORD_TOKEN);
} catch (error) {
  const reason = (error as Error).message;
  console.error('Discord login failed:', reason);
  if (/disallowed intents/i.test(reason)) {
    console.error('Turn on Message Content Intent in the Developer Portal, under Bot.');
  }
  process.exit(1);
}
