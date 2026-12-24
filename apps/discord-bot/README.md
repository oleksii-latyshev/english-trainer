# Discord bot

Eva in a Discord voice channel: join a channel alone and talk. After the talk she sends up to three
corrections in a direct message. Prototype, not yet connected to the app's Mistakes.

| Channel | Eva |
| :--- | :--- |
| any voice channel | a friend: talks a lot, rarely corrects, notes mistakes quietly |
| a name with "lesson", "teacher", "урок" or "учитель" | a teacher: softly corrects your usual mistakes while you talk |

In both, ask in Russian how to say something, and she explains briefly in Russian and lets you try.

After a talk Eva writes in the chat of the same voice channel, one thing at a time: up to three word cards,
up to three questions with answer buttons, and a small writing task for tomorrow.

- **Write** in that chat or in a direct message: Eva reads it as homework or a question, answers and shows a
  better version. The mistakes come back tomorrow as questions, and in the next voice talk she listens for them.
- **Repeat**: a right answer returns in 1, 3, 7, 14 and 30 days, a wrong one tomorrow. While the bot runs, what is
  due arrives once a day after 10:00 (`DAILY_HOUR`).
- **Commands**: `/practice` repeats what is due now, `/card` makes a card for any word, also from Russian.
  With your own description, or for a word that already has a card, it uses no AI.

Every card is the same vector template drawn on this computer; only the text changes. The picture uses no tokens.
After a talk the texts of all cards and questions come from one short Gemini request.

When Gemini Live is out of quota or unreachable, the talk goes on without it: the recording goes to the
ordinary Gemini API, and if that fails too, Whisper and Apple's model on this Mac answer. The backup voice
is the one from the installed app and speaks only English; Apple's model only chats and never corrects.
Live is tried again after 30 minutes.

- Joins only the bot owner, only while they are alone in the channel, and leaves when anyone else comes in.
- Speech and your chat messages go to the Gemini API. Only the owner's messages are read. On the free tier Google may use it to improve its products.
- Audio is not saved. Transcripts, notes, cards and remembered facts stay in `data/` on this computer.
- Reads the latest open mistakes from the app's local database, read-only, when it is on the same Mac.

## Run

Needs Node 24 or newer. The backup needs the installed diena app (or English Trainer, its earlier name) with its natural voice and the
`small.en` model, and `whisper-server` (`brew install whisper.cpp`).

1. Create an application in the [Discord Developer Portal](https://discord.com/developers/applications)
   and copy its token from **Bot**. On the same page turn on **Message Content Intent**, so Eva can read
   your homework.
2. Invite it to your own server from **OAuth2 › URL Generator**: scopes `bot` and `applications.commands`,
   permissions **View Channels**, **Send Messages**, **Embed Links**, **Attach Files**, **Connect** and **Speak**.
3. Copy `.env.example` to `.env.local` and fill in both keys. The file is ignored by git.
4. From the repository root: `bun install`, then `bun run --cwd apps/discord-bot start`.

`PAUSE_MS` is how long Eva waits after you stop speaking. `bun run --cwd apps/discord-bot test` tests the audio path and
reconnecting against a local fake of Gemini, without keys.
`bun run --cwd apps/discord-bot check:local` does the same for the backup, with the real voice, Whisper and Apple model of this Mac.
