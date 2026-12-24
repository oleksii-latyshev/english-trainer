import type { AnswerShape } from '@/core/ipc/bindings/AnswerShape';
import type { ConnectorCard } from '@/core/ipc/bindings/ConnectorCard';

export const answerShape: AnswerShape = {
  sequence: 2,
  question: 'Do you prefer working from home or from the office?',
  answer:
    'I like working from home because I can focus more and I do not lose time on the way to work and also my cat is there.',
  ratings: [
    { part: 'point', status: 'present' },
    { part: 'reason', status: 'weak' },
    { part: 'example', status: 'missing' },
    { part: 'wrap_up', status: 'missing' },
  ],
  summary:
    'Your point is clear, but your reasons run together and the answer stops without an ending.',
  reshaped: [
    { part: 'point', text: 'I prefer working from home.' },
    { part: 'reason', text: 'I can focus more, and I do not lose time on the way to work.' },
    { part: 'example', text: 'For example, my cat is there, which makes me calm.' },
    { part: 'wrap_up', text: 'So, overall, home works better for me.' },
  ],
};

export const connectorCard: ConnectorCard = {
  word: 'however',
  why: 'It joins two ideas that pull in different directions.',
  example: 'I like the office; however, I focus better at home.',
  in_session: 2,
  aim: 2,
  trend: [0, 1, 0, 1, 2],
  streak: 1,
  needed: 3,
  is_done: false,
  since: '2026-12-08',
};

export const unusedConnectorCard: ConnectorCard = {
  ...connectorCard,
  in_session: 0,
  trend: [1, 0, 1, 2, 0],
};

export const doneConnectorCard: ConnectorCard = { ...connectorCard, streak: 3, is_done: true };
