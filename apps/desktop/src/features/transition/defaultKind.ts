import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import type { AddableKind } from './ADDABLE_KINDS';

const OPAQUE_BLACK = 0x000000ff;
const HALFWAY = 50;
const SOFTNESS = 0.03;
const MOVE_PATH = { easing: { kind: 'inOut', function: 'cubic' }, curve: 0 } as const;
const MOVE_ZOOM = 0;

/** A new transition of `type` with the settings it starts with. */
export function defaultKind(type: AddableKind): TransitionKind {
  switch (type) {
    case 'swipe':
      return { type, direction: 'left', swipeIn: false };
    case 'slide':
      return { type, direction: 'left' };
    case 'fadeToColor':
      return { type, rgba: OPAQUE_BLACK, switchPoint: HALFWAY };
    case 'lumaWipe':
      return { type, image: 'linear-h', softness: SOFTNESS, invert: false };
    case 'move':
      return {
        type,
        matched: MOVE_PATH,
        appearing: { path: MOVE_PATH, position: 'left', zoom: MOVE_ZOOM, fade: false },
        disappearing: { path: MOVE_PATH, position: 'right', zoom: MOVE_ZOOM, fade: false },
        switchPoint: HALFWAY,
      };
    case 'stinger':
      return {
        type,
        path: '',
        point: { unit: 'ms', value: 0 },
        hwDecode: true,
        preload: false,
        monitoring: 'off',
        audioFade: 'fadeOutFadeIn',
        matte: null,
      };
  }
}
