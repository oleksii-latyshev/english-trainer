export type Mode = 'friend' | 'teacher';
type Outcome = 'self_fixed' | 'repeated' | 'not_fixed' | 'not_raised';
export type Note = { said: string; better: string; why: string; outcome: Outcome; at: number };
export type Line = { who: 'learner' | 'eva'; text: string; at: number };
export type Handlers = {
  onAudio: (mono24k: Buffer) => void;
  onInterrupted: () => void;
  onTurnEnd: () => void;
  onFailure: (reason: string) => void;
};
export type Conversation = { hear: (mono16k: Buffer) => void; close: () => void };

const OUTCOMES: readonly string[] = ['self_fixed', 'repeated', 'not_fixed', 'not_raised'];

export class Talk {
  readonly startedAt = Date.now();
  readonly lines: Line[] = [];
  readonly notes: Note[] = [];
  readonly mode: Mode;

  constructor(mode: Mode) {
    this.mode = mode;
  }

  add(who: Line['who'], text?: string) {
    if (!text) return;
    const last = this.lines.at(-1);
    if (last?.who === who) last.text += text;
    else this.lines.push({ who, text, at: Date.now() - this.startedAt });
  }

  note(args: Record<string, unknown> = {}) {
    if (!args.said || !args.better) return;
    const outcome = String(args.outcome);
    this.notes.push({
      said: String(args.said),
      better: String(args.better),
      why: String(args.why ?? ''),
      outcome: OUTCOMES.includes(outcome) ? (outcome as Outcome) : 'not_raised',
      at: Date.now() - this.startedAt,
    });
  }
}
