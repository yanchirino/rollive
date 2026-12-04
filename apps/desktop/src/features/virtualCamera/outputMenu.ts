import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import type { VirtualCameraOutput } from '$src/shared/bindings/VirtualCameraOutput';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { listedScenes } from '../scenes/listedScenes';
import { VirtualCameraOutputKind } from './VirtualCameraOutputKind';

/** Program, preview, and one submenu each for scenes and sources. */
export function outputMenu(
  current: VirtualCameraOutput,
  collection: SceneCollection,
  choose: (output: VirtualCameraOutput) => void,
): MenuItem[] {
  const isCurrent = (type: VirtualCameraOutputKind, id?: string) =>
    current.type === type && (!('id' in current) || current.id === id);
  const scenes = listedScenes(collection).map((scene) => ({
    label: scene.name,
    checked: isCurrent(VirtualCameraOutputKind.Scene, scene.id),
    onselect: () => choose({ type: VirtualCameraOutputKind.Scene, id: scene.id }),
  }));
  const sources = collection.sources.map((source) => ({
    label: source.name,
    checked: isCurrent(VirtualCameraOutputKind.Source, source.id),
    onselect: () => choose({ type: VirtualCameraOutputKind.Source, id: source.id }),
  }));
  return [
    {
      label: t('virtualCamera.program'),
      checked: isCurrent(VirtualCameraOutputKind.Program),
      onselect: () => choose({ type: VirtualCameraOutputKind.Program }),
    },
    {
      label: t('virtualCamera.preview'),
      checked: isCurrent(VirtualCameraOutputKind.Preview),
      onselect: () => choose({ type: VirtualCameraOutputKind.Preview }),
    },
    { label: t('virtualCamera.scene'), children: scenes, disabled: scenes.length === 0 },
    { label: t('virtualCamera.source'), children: sources, disabled: sources.length === 0 },
  ];
}
