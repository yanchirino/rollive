import type { MaskMode } from '$src/shared/bindings/MaskMode';
import type { MessageKey } from '$src/shared/i18n/types';

export const maskModes: readonly { value: MaskMode; label: MessageKey }[] = [
  { value: 'alphaFromAlpha', label: 'filters.mask.alphaFromAlpha' },
  { value: 'alphaFromColor', label: 'filters.mask.alphaFromColor' },
  { value: 'multiply', label: 'filters.mask.multiply' },
  { value: 'add', label: 'filters.mask.add' },
  { value: 'subtract', label: 'filters.mask.subtract' },
];
