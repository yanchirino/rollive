import type { ProjectorKind } from '$src/shared/bindings/ProjectorKind';
import { t } from '$src/shared/i18n/translator.svelte';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { openProjector } from './openProjector';
import { loadMonitors, projectorMonitors } from './projectorMonitors.svelte';

/** Full screen on each display, or in a window. */
export function projectorTargets(kind: ProjectorKind): MenuItem[] {
  // The list shown is the last one fetched; refreshing now keeps the next menu current.
  void loadMonitors();
  const monitors = projectorMonitors.list;
  return [
    {
      label: t('projector.fullscreen'),
      disabled: monitors.length === 0,
      children: monitors.map((monitor, index) => ({
        label: monitor.name
          ? t('projector.monitor', { n: index + 1, name: monitor.name })
          : t('projector.monitorUnnamed', { n: index + 1 }),
        onselect: () => void openProjector(kind, monitor),
      })),
    },
    { label: t('projector.windowed'), onselect: () => void openProjector(kind, null) },
  ];
}

/** The «Projector» submenu for `kind`. */
export function projectorMenu(kind: ProjectorKind, separated = false): MenuItem {
  return { label: t('projector.menu'), children: projectorTargets(kind), separated };
}
