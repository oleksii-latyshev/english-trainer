import type { Page } from '@playwright/test';
import type { AnswerShape } from '@/core/ipc/bindings/AnswerShape';
import type { ConnectorCard } from '@/core/ipc/bindings/ConnectorCard';
import type { CrutchCard } from '@/core/ipc/bindings/CrutchCard';

type Cards = {
  crutch: CrutchCard | null;
  connector: ConnectorCard | null;
  shape: AnswerShape | null;
};

export class CrutchBackend {
  private cards: Cards = { crutch: null, connector: null, shape: null };

  constructor(private readonly page: Page) {}

  showing(card: CrutchCard): this {
    this.cards.crutch = card;
    return this;
  }

  showingConnector(card: ConnectorCard): this {
    this.cards.connector = card;
    return this;
  }

  showingShape(shape: AnswerShape): this {
    this.cards.shape = shape;
    return this;
  }

  async install(): Promise<void> {
    await this.page.addInitScript((cards: Cards) => {
      const harness = window.__ET_HARNESS__;
      const internals = window.__TAURI_INTERNALS__;
      const originalInvoke = internals.invoke;
      const answers: Record<string, unknown> = {
        get_crutch_card: cards.crutch,
        get_connector_card: cards.connector,
        get_answer_shape: cards.shape,
      };
      internals.invoke = async (command, args = {}) => {
        if (!(command in answers)) return originalInvoke(command, args);
        harness.calls.push({ command, args });
        return answers[command];
      };
    }, this.cards);
  }
}
