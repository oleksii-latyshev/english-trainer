import { createTV } from 'tailwind-variants/config';

export const tv = createTV({
  twMergeConfig: {
    override: { conflictingClassGroups: { 'font-size': [] } },
    extend: {
      classGroups: {
        'font-size': [{ text: ['caption', 'control', 'body', 'cue', 'phrase', 'pip'] }],
        leading: [{ leading: ['copy'] }],
        rounded: [{ rounded: ['card', 'nav', 'control', 'swatch-body', 'swatch-leaf'] }],
        shadow: [
          { shadow: ['overlay', 'control', 'primary', 'sky', 'glow', 'knob', 'key', 'nav-active'] },
        ],
      },
    },
  },
});
