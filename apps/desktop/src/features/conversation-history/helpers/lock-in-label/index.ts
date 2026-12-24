export function lockInLabel(mistakeCount: number, day: string, minutes: number): string {
  const noun = mistakeCount === 1 ? 'mistake' : 'mistakes';
  const verb = mistakeCount === 1 ? 'is' : 'are';
  return `${mistakeCount} ${noun} from ${day} ${verb} not locked in yet · ${minutes} min`;
}
