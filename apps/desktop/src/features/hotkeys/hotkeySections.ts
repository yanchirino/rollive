import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { ItemHotkey } from '$src/shared/bindings/ItemHotkey';
import type { Scene } from '$src/shared/bindings/Scene';
import type { Source } from '$src/shared/bindings/Source';
import type { Transitions } from '$src/shared/bindings/Transitions';
import { t } from '$src/shared/i18n/translator.svelte';
import { quickLabel } from '../transition/quickLabel';
import { HotkeyGroup } from './HotkeyGroup';
import type { HotkeyRow } from './HotkeyRow';
import type { HotkeySection } from './HotkeySection';
import { FRONTEND_HOTKEYS, hotkeyInfo } from './hotkeyCatalog';
import { SOURCE_HOTKEYS } from './SOURCE_HOTKEYS';

export interface HotkeyOwners {
  sources: readonly Source[];
  scenes: readonly Scene[];
  transitions?: Transitions;
}

const ITEM_HOTKEYS: readonly ItemHotkey[] = ['show', 'hide'];
const FRONTEND = Object.keys(FRONTEND_HOTKEYS) as FrontendAction[];

const actionRow = (target: HotkeyTarget, owner?: string): HotkeyRow => {
  const label = t(hotkeyInfo(target).label);
  return {
    target,
    label,
    fullLabel: owner ? t('hotkeys.ofSource', { action: label, source: owner }) : label,
  };
};

function frontendSection(key: HotkeyGroup, heading: string): HotkeySection {
  const rows = FRONTEND.filter((action) => FRONTEND_HOTKEYS[action].group === key).map((action) =>
    actionRow({ type: 'frontend', action }),
  );
  return { key, heading, rows };
}

/** Every action that can take a hotkey, grouped by what it acts on. */
export function hotkeySections({ sources, scenes, transitions }: HotkeyOwners): HotkeySection[] {
  const listed = scenes.filter((s) => s.kind === 'scene');
  const select = t('hotkeys.selectScene');
  const quickHeading = t('hotkeys.section.quick');
  const owners = sources.filter((s) => SOURCE_HOTKEYS[s.kind.type]);
  const nameOf = (id: string) => sources.find((s) => s.id === id)?.name ?? '';
  const sections: HotkeySection[] = [
    frontendSection(HotkeyGroup.Output, t('hotkeys.group.output')),
    frontendSection(HotkeyGroup.Scenes, t('hotkeys.group.scenes')),
    frontendSection(HotkeyGroup.Chat, t('hotkeys.group.chat')),
    {
      key: 'scene',
      heading: select,
      rows: listed.map((scene): HotkeyRow => ({
        target: { type: 'scene', scene: scene.id },
        label: scene.name,
        fullLabel: t('hotkeys.ofSource', { action: select, source: scene.name }),
      })),
    },
    {
      key: 'quick',
      heading: quickHeading,
      rows: (transitions?.quick ?? []).map((quick): HotkeyRow => {
        const label = quickLabel(quick, transitions?.list ?? []);
        return {
          target: { type: 'quickTransition', quick: quick.id },
          label,
          fullLabel: t('hotkeys.ofSource', { action: quickHeading, source: label }),
        };
      }),
    },
    ...owners.map((owner): HotkeySection => ({
      key: `source:${owner.id}`,
      heading: owner.name,
      rows: (SOURCE_HOTKEYS[owner.kind.type] ?? []).map((action) =>
        actionRow({ type: 'source', source: owner.id, action }, owner.name),
      ),
    })),
    ...listed.flatMap((scene) =>
      scene.items.map((item): HotkeySection => {
        const heading = t('hotkeys.itemOf', { scene: scene.name, item: nameOf(item.source) });
        return {
          key: `item:${scene.id}:${item.id}`,
          heading,
          rows: ITEM_HOTKEYS.map((action) =>
            actionRow({ type: 'item', scene: scene.id, item: item.id, action }, heading),
          ),
        };
      }),
    ),
  ];
  return sections.filter((section) => section.rows.length > 0);
}
