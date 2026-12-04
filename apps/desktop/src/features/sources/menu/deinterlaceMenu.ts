import type { DeinterlaceMode } from '$src/shared/bindings/DeinterlaceMode';
import type { FieldOrder } from '$src/shared/bindings/FieldOrder';
import type { Source } from '$src/shared/bindings/Source';
import type { MenuItem } from '$src/shared/ui/MenuItem';
import { t } from '$src/shared/i18n/translator.svelte';
import { applySceneCommand } from '../../setups/setupStore.svelte';
import { choiceItems } from './choiceItems';

const MODES: readonly DeinterlaceMode[] = [
  'disable',
  'discard',
  'retro',
  'linear',
  'linear2x',
  'blend',
  'blend2x',
  'yadif',
  'yadif2x',
];
const FIELD_ORDERS: readonly FieldOrder[] = ['top', 'bottom'];

/** Mode and field order of a source's deinterlacing, shared by every item showing it. */
export function deinterlaceMenu(source: Source): MenuItem[] {
  const { deinterlace } = source;
  const set = (next: typeof deinterlace) =>
    void applySceneCommand({ op: 'setDeinterlace', source: source.id, deinterlace: next });
  const modes = choiceItems(
    MODES,
    deinterlace.mode,
    (mode) => t(`deinterlace.${mode}`),
    (mode) => set({ ...deinterlace, mode }),
  );
  const orders = choiceItems(
    FIELD_ORDERS,
    deinterlace.fieldOrder,
    (order) => t(`fieldOrder.${order}`),
    (fieldOrder) => set({ ...deinterlace, fieldOrder }),
  ).map((entry, n) =>
    n === 0 ? { ...entry, separated: true, heading: t('menu.fieldOrder') } : entry,
  );
  return [...modes, ...orders];
}
