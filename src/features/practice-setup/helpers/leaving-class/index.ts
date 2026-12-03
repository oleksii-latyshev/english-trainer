const LEAVING = 'translate-y-4 opacity-0 motion-reduce:translate-y-0';
const STAYING = 'transition duration-350 ease-in';

export function leavingClass(isLeaving: boolean): string {
  return isLeaving ? `${STAYING} ${LEAVING}` : STAYING;
}
