export const WizardStep = {
  Usage: 0,
  Video: 1,
  Test: 2,
  Result: 3,
} as const;

export type WizardStep = (typeof WizardStep)[keyof typeof WizardStep];
