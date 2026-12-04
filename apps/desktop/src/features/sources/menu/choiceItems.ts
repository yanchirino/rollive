import type { MenuItem } from '$src/shared/ui/MenuItem';

/** One checkable entry per value, the current one checked. */
export function choiceItems<T extends string>(
  values: readonly T[],
  current: T,
  label: (value: T) => string,
  pick: (value: T) => void,
): MenuItem[] {
  return values.map((value) => ({
    label: label(value),
    checked: value === current,
    onselect: () => pick(value),
  }));
}
