import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { PropertiesTab } from '../properties/PropertiesTab';
import { openProperties } from '../../studio/studioStore.svelte';
import { CenterAxis } from '../../transform/CenterAxis';
import { FlipAxis } from '../../transform/FlipAxis';
import { flipItem } from '../../transform/flipItem';
import { resetTransform } from '../../transform/resetTransform';
import { rotateBy } from '../../transform/rotateBy';
import { toScreen } from '../../transform/toScreen';
import { centerSelected } from '../../transform/centerSelected';
import { transformSelected } from '../../transform/transformSelected';
import type { ItemMenuContext } from './ItemMenuContext';

const QUARTER = 90;
const HALF = 180;

/** The Transformar submenu; every action edits all selected, unlocked items. */
export function transformMenu({ collection, scene, item, canvas }: ItemMenuContext): MenuItem[] {
  const { sources } = collection;
  const each = (change: Parameters<typeof transformSelected>[2]) => () =>
    void transformSelected(scene, sources, change);
  const center = (axis: CenterAxis) => () => void centerSelected(scene, sources, canvas, axis);
  const turn = (degrees: number) => each((i) => rotateBy(i.transform, i.source, degrees));
  return [
    {
      label: t('menu.editTransform'),
      onselect: () => openProperties(scene.id, item.id, PropertiesTab.Transform),
    },
    { label: t('menu.resetTransform'), onselect: each(() => resetTransform()) },
    { label: t('menu.rotateRight'), separated: true, onselect: turn(QUARTER) },
    { label: t('menu.rotateLeft'), onselect: turn(-QUARTER) },
    { label: t('menu.rotate180'), onselect: turn(HALF) },
    {
      label: t('menu.flipHorizontal'),
      separated: true,
      onselect: each((i) => flipItem(i.transform, FlipAxis.Horizontal)),
    },
    {
      label: t('menu.flipVertical'),
      onselect: each((i) => flipItem(i.transform, FlipAxis.Vertical)),
    },
    {
      label: t('menu.fitScreen'),
      separated: true,
      onselect: each((i) => toScreen(i.transform, canvas, 'fit')),
    },
    {
      label: t('menu.fillScreen'),
      onselect: each((i) => toScreen(i.transform, canvas, 'fill')),
    },
    {
      label: t('menu.stretchScreen'),
      onselect: each((i) => toScreen(i.transform, canvas, 'stretch')),
    },
    { label: t('menu.center'), onselect: center(CenterAxis.Both) },
    { label: t('menu.centerVertical'), onselect: center(CenterAxis.Vertical) },
    { label: t('menu.centerHorizontal'), onselect: center(CenterAxis.Horizontal) },
  ];
}
