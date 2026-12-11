import type { OverlayStyle } from '$src/shared/bindings/OverlayStyle';
import type { MessageKey } from '$src/shared/i18n/types';

export const overlayStyles: Record<OverlayStyle, MessageKey> = {
  panel: 'overlay.style.panel',
  banner: 'overlay.style.banner',
  minimal: 'overlay.style.minimal',
};
