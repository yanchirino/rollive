import type { WizardUsage as WizardUsageName } from '$src/shared/bindings/WizardUsage';

export type WizardUsage = WizardUsageName;

export const WizardUsage = {
  Stream: 'stream',
  Record: 'record',
  Both: 'both',
} as const satisfies Record<string, WizardUsage>;
