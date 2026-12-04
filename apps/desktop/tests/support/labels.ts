import type { MenuItem } from '$src/shared/ui/MenuItem';

export const labels = (items: readonly MenuItem[] | undefined) => items?.map((i) => i.label);
