import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import type { AddableKind } from './ADDABLE_KINDS';

const OPAQUE_BLACK = 0x000000ff;
const HALFWAY = 50;
const SOFTNESS = 0.03;

/** A new transition of `type` with the settings it starts with. */
export function defaultKind(type: AddableKind): TransitionKind {
  switch (type) {
    case 'cut':
      return { type };
    case 'swipe':
      return { type, direction: 'left', swipeIn: false };
    case 'slide':
      return { type, direction: 'left' };
    case 'fadeToColor':
      return { type, rgba: OPAQUE_BLACK, switchPoint: HALFWAY };
    case 'lumaWipe':
      return { type, image: 'linear-h', softness: SOFTNESS, invert: false };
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
