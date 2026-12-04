import type { SceneCollection } from '$src/shared/bindings/SceneCollection';
import { t } from '$src/shared/i18n/translator.svelte';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { listedScenes } from '../scenes/listedScenes';
import { hasVideo } from '../sources/properties/hasVideo';
import { projectorTargets } from './projectorMenu';

/** Every kind of projector: preview, program, each scene, each visual source and multiview. */
export function projectorsMenu(collection: SceneCollection): MenuItem[] {
  const scenes = listedScenes(collection);
  const sources = collection.sources.filter((s) => s.kind.type !== 'group' && hasVideo(s.kind));
  return [
    { label: t('studio.preview'), children: projectorTargets({ type: 'preview' }) },
    { label: t('studio.program'), children: projectorTargets({ type: 'program' }) },
    {
      label: t('projector.scene'),
      disabled: scenes.length === 0,
      children: scenes.map((scene) => ({
        label: scene.name,
        children: projectorTargets({ type: 'scene', scene: scene.id }),
      })),
    },
    {
      label: t('projector.source'),
      disabled: sources.length === 0,
      children: sources.map((source) => ({
        label: source.name,
        children: projectorTargets({ type: 'source', source: source.id }),
      })),
    },
    { label: t('multiview.title'), children: projectorTargets({ type: 'multiview' }) },
  ];
}
