import type { MessageKey } from '$src/shared/i18n/types';
import { WizardStep } from './WizardStep';

export const stepLabels: Record<WizardStep, MessageKey> = {
  [WizardStep.Usage]: 'wizard.step.usage',
  [WizardStep.Video]: 'wizard.step.video',
  [WizardStep.Test]: 'wizard.step.test',
  [WizardStep.Result]: 'wizard.step.result',
};
