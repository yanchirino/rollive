import type { FilterKind } from '$src/shared/bindings/FilterKind';
import type { MessageKey } from '$src/shared/i18n/types';

/** Packed `0xRRGGBBAA` colour settings each filter shows as a swatch. */
export const filterColors: Partial<
  Record<FilterKind['type'], { key: string; label: MessageKey }[]>
> = {
  colorCorrection: [
    { key: 'multiply', label: 'filters.multiplyColor' },
    { key: 'add', label: 'filters.addColor' },
  ],
  imageMask: [{ key: 'color', label: 'filters.maskColor' }],
};
