import type { DownscaleFilter } from '$src/shared/bindings/DownscaleFilter';
import type { MessageKey } from '$src/shared/i18n/types';

export const SCALE_FILTERS: readonly { value: DownscaleFilter; label: MessageKey }[] = [
  { value: 'bilinear', label: 'video.filter.bilinear' },
  { value: 'area', label: 'video.filter.area' },
  { value: 'bicubic', label: 'video.filter.bicubic' },
  { value: 'lanczos', label: 'video.filter.lanczos' },
];
