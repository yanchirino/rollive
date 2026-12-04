import type { BlendMethod } from '$src/shared/bindings/BlendMethod';
import type { BlendMode } from '$src/shared/bindings/BlendMode';
import type { ScaleFilter } from '$src/shared/bindings/ScaleFilter';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { TransitionPhase } from '../../itemTransition/TransitionPhase';
import { openItemTransition } from '../../itemTransition/itemTransitionState.svelte';
import { projectorMenu } from '../../projector/projectorMenu';
import { applySceneCommand } from '../../setups/setupStore.svelte';
import { selectedIn } from '../../transform/selection.svelte';
import { transformSelected } from '../../transform/transformSelected';
import { copyTransform, transformClipboard } from '../../transform/transformClipboard.svelte';
import {
  copyItems,
  pasteDuplicates,
  pasteReferences,
  sourceClipboard,
} from '../clipboard/sourceClipboard.svelte';
import { nextGroupName } from '../groups/nextGroupName';
import { hasVideo } from '../properties/hasVideo';
import { isAsyncVideo } from '../isAsyncVideo';
import { currentSizes } from '../size/currentSizes';
import { sourceMenuItems } from '../sourceMenuItems';
import type { ItemMenuContext } from './ItemMenuContext';
import { choiceItems } from './choiceItems';
import { deinterlaceMenu } from './deinterlaceMenu';
import { transformMenu } from './transformMenu';

const SCALE_FILTERS: readonly ScaleFilter[] = [
  'disable',
  'point',
  'bilinear',
  'bicubic',
  'lanczos',
  'area',
];
const BLEND_MODES: readonly BlendMode[] = [
  'normal',
  'additive',
  'subtract',
  'screen',
  'multiply',
  'lighten',
  'darken',
];
const BLEND_METHODS: readonly BlendMethod[] = ['default', 'srgbOff'];

/** The full menu of an item on the canvas or in the sources panel. Actions that make sense for
 * several items act on the whole selection. */
export function itemMenuItems(ctx: ItemMenuContext): MenuItem[] {
  const { collection, scene, item } = ctx;
  const source = collection.sources.find((s) => s.id === item.source);
  const selected = selectedIn(scene.id);
  const picked = scene.items.filter((i) => selected.includes(i.id));
  const isGroup = (id: string) =>
    collection.sources.find((s) => s.id === id)?.kind.type === 'group';
  const target = { scene: scene.id, item: item.id };
  const copied = transformClipboard.copied;
  const entries: MenuItem[] = [
    { label: t('menu.transform'), children: transformMenu(ctx) },
    {
      label: t('menu.scaleFilter'),
      children: choiceItems(
        SCALE_FILTERS,
        item.scaleFilter,
        (v) => t(`scaleFilter.${v}`),
        (filter) => void applySceneCommand({ op: 'setScaleFilter', ...target, filter }),
      ),
    },
    {
      label: t('menu.blendMode'),
      children: choiceItems(
        BLEND_MODES,
        item.blendMode,
        (v) => t(`blendMode.${v}`),
        (mode) => void applySceneCommand({ op: 'setBlendMode', ...target, mode }),
      ),
    },
    {
      label: t('menu.blendMethod'),
      children: choiceItems(
        BLEND_METHODS,
        item.blendMethod,
        (v) => t(`blendMethod.${v}`),
        (method) => void applySceneCommand({ op: 'setBlendMethod', ...target, method }),
      ),
    },
    {
      label: t('menu.showTransition'),
      separated: true,
      onselect: () => openItemTransition(scene.id, item.id, TransitionPhase.Show),
    },
    {
      label: t('menu.hideTransition'),
      onselect: () => openItemTransition(scene.id, item.id, TransitionPhase.Hide),
    },
  ];
  if (source && isAsyncVideo(source.kind)) {
    entries.push({
      label: t('menu.deinterlace'),
      separated: true,
      children: deinterlaceMenu(source),
    });
  }
  if (source && hasVideo(source.kind)) {
    entries.push(projectorMenu({ type: 'source', source: source.id }, true));
  }
  entries.push(
    {
      label: t('menu.group'),
      separated: true,
      disabled: picked.length === 0 || picked.some((i) => isGroup(i.source)),
      onselect: () =>
        void applySceneCommand({
          op: 'groupItems',
          scene: scene.id,
          items: picked.map((i) => i.id),
          name: nextGroupName(collection.sources),
          sizes: currentSizes(),
        }),
    },
    {
      label: t('menu.ungroup'),
      disabled: !isGroup(item.source),
      onselect: () => void applySceneCommand({ op: 'ungroup', ...target }),
    },
    {
      label: t('menu.duplicate'),
      separated: true,
      onselect: () => void applySceneCommand({ op: 'duplicate', ...target, into: scene.id }),
    },
    { label: t('menu.copy'), onselect: () => copyItems(scene, selected) },
    {
      label: t('menu.pasteReference'),
      disabled: sourceClipboard.items.length === 0,
      onselect: () => void pasteReferences(scene),
    },
    {
      label: t('menu.pasteDuplicate'),
      disabled: sourceClipboard.items.length === 0,
      onselect: () => void pasteDuplicates(scene),
    },
    {
      label: t('menu.copyTransform'),
      separated: true,
      onselect: () => copyTransform(item.transform),
    },
    {
      label: t('menu.pasteTransform'),
      disabled: copied === null,
      onselect: () =>
        void (copied && transformSelected(scene, collection.sources, () => ({ ...copied }))),
    },
  );
  const [first, ...rest] = sourceMenuItems(scene.id, item.id, scene.items);
  return [...entries, ...(first ? [{ ...first, separated: true }, ...rest] : [])];
}
