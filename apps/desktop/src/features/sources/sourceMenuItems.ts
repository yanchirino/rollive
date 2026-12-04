import type { MenuItem } from '$src/shared/ui/MenuItem';
import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneItem } from '$src/shared/bindings/SceneItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { applySceneCommand } from '../setups/setupStore.svelte';
import { openProperties } from '../studio/studioStore.svelte';

/** Actions on `item` of a scene holding `items` (stored bottom to top), shared by the canvas,
 * the sources panel and the mixer. Removing only takes the source out of this scene; stacking
 * order only exists for sources with a picture. */
export function sourceMenuItems(
  scene: SceneId,
  item: SceneItem['id'],
  items: readonly SceneItem[],
  visual = true,
): MenuItem[] {
  const index = items.findIndex((i) => i.id === item);
  const top = items.length - 1;
  const move = (to: number) => () => applySceneCommand({ op: 'moveItem', scene, item, to });
  const order: MenuItem[] = [
    { label: t('sources.toFront'), disabled: index >= top, onselect: move(top) },
    { label: t('sources.forward'), disabled: index >= top, onselect: move(index + 1) },
    { label: t('sources.backward'), disabled: index <= 0, onselect: move(index - 1) },
    { label: t('sources.toBack'), disabled: index <= 0, onselect: move(0) },
  ];
  return [
    { label: t('sources.properties'), onselect: () => openProperties(scene, item) },
    ...(visual ? order : []),
    {
      label: t('sources.remove'),
      danger: true,
      onselect: () => applySceneCommand({ op: 'removeItem', scene, item }),
    },
  ];
}
