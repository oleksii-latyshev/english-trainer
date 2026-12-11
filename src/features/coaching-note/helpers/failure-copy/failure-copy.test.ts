import { describe, expect, it } from 'bun:test';
import { answerFailureCopy, uncheckedCopy } from '.';

describe('answerFailureCopy', () => {
  it('names the reason and the way forward', () => {
    expect(answerFailureCopy('signed_out')).toEqual({
      message: 'Claude Code is not signed in. Run this in Terminal, then Retry:',
      command: 'claude auth login',
    });
    expect(answerFailureCopy('timeout').message).toBe('Checking this answer took too long.');
    expect(answerFailureCopy('other').message).toBe('Couldn’t check this answer.');
  });
});

describe('uncheckedCopy', () => {
  it('says nothing when every answer was checked or is still waiting', () => {
    expect(uncheckedCopy([{ state: 'pending' }, { state: 'paused' }])).toBeNull();
  });

  it('counts the failed answers and names the reason the learner can fix first', () => {
    expect(
      uncheckedCopy([
        { state: 'failed', reason: 'timeout' },
        { state: 'failed', reason: 'signed_out' },
        { state: 'pending' },
      ]),
    ).toEqual({
      message:
        '2 of 3 answers could not be checked. Claude Code is not signed in. Sign in, then go back and Retry.',
      command: null,
    });
  });

  it('says none could be checked when every answer failed', () => {
    expect(uncheckedCopy([{ state: 'failed', reason: 'other' }])?.message).toBe(
      'None of your answers could be checked. Go back and Retry.',
    );
  });
});
