import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import type { ProjectorKind } from '$src/shared/bindings/ProjectorKind';
import { projectorTargets } from '../projector/projectorMenu';
import { previewDisplay, setPreviewEnabled } from './previewDisplay.svelte';

/**
 * Right-click menu of a canvas the operator edits: projectors, for the canvases that have them,
 * plus turning its render off.
 */
export function previewMenu(kind?: ProjectorKind): MenuItem[] {
  return [
    ...(kind ? projectorTargets(kind) : []),
    {
      label: t(previewDisplay.enabled ? 'preview.disable' : 'preview.enable'),
      onselect: () => void setPreviewEnabled(!previewDisplay.enabled),
    },
  ];
}
