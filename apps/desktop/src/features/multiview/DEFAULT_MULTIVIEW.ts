import type { MultiviewPrefs } from '$src/shared/bindings/MultiviewPrefs';

/** Shown until the saved preferences load. */
export const DEFAULT_MULTIVIEW: MultiviewPrefs = {
  layout: 'horizontalTop8',
  labels: true,
  safeArea: false,
  clickToSwitch: true,
};
