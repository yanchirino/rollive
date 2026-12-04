import type { MultiviewLayout } from '$src/shared/bindings/MultiviewLayout';
import type { MessageKey } from '$src/shared/i18n/types';

export const MULTIVIEW_LAYOUTS: readonly { value: MultiviewLayout; label: MessageKey }[] = [
  { value: 'horizontalTop8', label: 'multiview.layout.horizontalTop8' },
  { value: 'horizontalBottom8', label: 'multiview.layout.horizontalBottom8' },
  { value: 'verticalLeft8', label: 'multiview.layout.verticalLeft8' },
  { value: 'verticalRight8', label: 'multiview.layout.verticalRight8' },
  { value: 'horizontalTop18', label: 'multiview.layout.horizontalTop18' },
  { value: 'horizontalTop24', label: 'multiview.layout.horizontalTop24' },
  { value: 'scenesOnly4', label: 'multiview.layout.scenesOnly4' },
  { value: 'scenesOnly9', label: 'multiview.layout.scenesOnly9' },
  { value: 'scenesOnly16', label: 'multiview.layout.scenesOnly16' },
  { value: 'scenesOnly25', label: 'multiview.layout.scenesOnly25' },
];
