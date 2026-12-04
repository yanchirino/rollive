import type { MatteLayout } from '$src/shared/bindings/MatteLayout';
import type { MessageKey } from '$src/shared/i18n/types';

export const MATTE_LAYOUTS: Record<MatteLayout, MessageKey> = {
  horizontal: 'transition.matte.horizontal',
  vertical: 'transition.matte.vertical',
  separateFile: 'transition.matte.separateFile',
  mask: 'transition.matte.mask',
};
