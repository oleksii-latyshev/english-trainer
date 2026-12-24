export const retellPrompt = 'Tell me about a bug you chased recently.';

export const retellTranscripts = [
  'Last week I chased a memory leak in the parser. It crashed after an hour and I had to find the reason.',
  'Last week I chased a memory leak in the parser. It crashed after an hour, so I found the reason.',
  'I chased a memory leak in the parser last week and found the reason.',
] as const;

export const retellOutcome = {
  session_id: 41,
  result: {
    metrics: [
      {
        kind: 'pace',
        label: 'Pace',
        unit: 'words a minute',
        values: [92, 108, 121],
        reading: 'Faster each time: 92 → 108 → 121 wpm',
      },
      {
        kind: 'pauses',
        label: 'Long pauses',
        unit: 'a minute',
        values: [3.5, 2.1, 1],
        reading: 'Smoother each time: 3.5 → 2.1 → 1 pauses a minute',
      },
      {
        kind: 'fillers',
        label: 'Fillers',
        unit: 'per 100 words',
        values: [4.2, 2.8, 1.5],
        reading: 'Cleaner each time: 4.2 → 2.8 → 1.5 per 100 words',
      },
      {
        kind: 'content',
        label: 'Same story',
        unit: '% of round 1 words in round 3',
        values: [78],
        reading: 'Most of your first telling came with you: 78% of its words',
      },
    ],
  },
} as const;
