type CancelKeyPress = {
  readonly key: string;
  readonly isRepeat: boolean;
  readonly isComposing: boolean;
  readonly hasModifier: boolean;
};

const CANCELLABLE = ['requesting', 'recording', 'transcribing'];

export function cancelsAnswer(press: CancelKeyPress, viewTag: string): boolean {
  if (press.key !== 'Escape' || press.isRepeat || press.isComposing || press.hasModifier) {
    return false;
  }
  return CANCELLABLE.includes(viewTag);
}
