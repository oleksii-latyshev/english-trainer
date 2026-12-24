import type { Platform } from '@/core/ipc';

export type PlatformWording = {
  readonly thisDevice: string;
  readonly systemName: string;
  readonly voiceSettingsPath: string;
  readonly microphoneSettingsPath: string;
  readonly translationSettingsNote: string;
  readonly translationPanelNote: string;
};

const WORDING: Record<Platform, PlatformWording> = {
  macos: {
    thisDevice: 'this Mac',
    systemName: 'macOS',
    voiceSettingsPath: 'macOS System Settings',
    microphoneSettingsPath: 'macOS System Settings → Privacy & Security → Microphone',
    translationSettingsNote:
      'Translation stays on this Mac. English explanations use Apple Intelligence and may be unavailable independently.',
    translationPanelNote:
      'Translation stays on this Mac. Conversation and practice remain in English.',
  },
  windows: {
    thisDevice: 'this computer',
    systemName: 'Windows',
    voiceSettingsPath: 'Windows Settings › Time & language › Speech',
    microphoneSettingsPath: 'Windows Settings › Privacy & security › Microphone',
    translationSettingsNote:
      'Selected words are sent to Gemini to be translated, then remembered on this computer.',
    translationPanelNote:
      'Selected words are sent to Gemini to be translated. Conversation and practice remain in English.',
  },
};

export function platformWording(platform: Platform | null): PlatformWording {
  return WORDING[platform ?? 'macos'];
}

export function offersAppleOnDevice(platform: Platform | null): boolean {
  return platform === 'macos';
}
