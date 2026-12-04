import type { MovePosition } from '$src/shared/bindings/MovePosition';
import type { MessageKey } from '$src/shared/i18n/types';

export const MOVE_POSITIONS: Record<MovePosition, MessageKey> = {
  inPlace: 'transition.position.inPlace',
  center: 'transition.position.center',
  awayFromCenter: 'transition.position.awayFromCenter',
  topLeft: 'transition.position.topLeft',
  top: 'transition.position.top',
  topRight: 'transition.position.topRight',
  right: 'transition.position.right',
  bottomRight: 'transition.position.bottomRight',
  bottom: 'transition.position.bottom',
  bottomLeft: 'transition.position.bottomLeft',
  left: 'transition.position.left',
};
