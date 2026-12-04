import type { Kind } from '$src/shared/types/Kind';
import type { FilterKind } from '$src/shared/bindings/FilterKind';
import type { MessageKey } from '$src/shared/i18n/types';

type BooleanKey<K> = { [P in keyof K]: K[P] extends boolean ? P : never }[keyof K] & string;

interface ToggleField<K> {
  key: BooleanKey<K>;
  label: MessageKey;
}

type Toggles = { [T in FilterKind['type']]?: ToggleField<Kind<FilterKind, T>>[] };

/** On/off settings each filter shows, before its sliders. */
export const filterToggles: Toggles = {
  lut: [{ key: 'passthroughAlpha', label: 'filters.passthroughAlpha' }],
  imageMask: [{ key: 'stretch', label: 'filters.stretch' }],
  scroll: [
    { key: 'looping', label: 'filters.looping' },
    { key: 'limitWidth', label: 'filters.limitWidth' },
    { key: 'limitHeight', label: 'filters.limitHeight' },
  ],
  scale: [{ key: 'undistort', label: 'filters.undistort' }],
};

export function togglesOf(kind: FilterKind): readonly { key: string; label: MessageKey }[] {
  return filterToggles[kind.type] ?? [];
}
