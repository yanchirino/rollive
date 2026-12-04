import type { MessageKey } from '$src/shared/i18n/types';
import { WizardUsage } from './WizardUsage';

export const usageLabels: Record<WizardUsage, MessageKey> = {
  [WizardUsage.Stream]: 'wizard.usage.stream',
  [WizardUsage.Record]: 'wizard.usage.record',
  [WizardUsage.Both]: 'wizard.usage.both',
};
