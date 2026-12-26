import type { MeterColors } from './MeterColors';

const TOKENS: Record<keyof MeterColors, string> = {
  ok: '--color-success-default',
  warn: '--color-warning-default',
  clip: '--color-live-default',
};

export function readMeterColors(element: Element): MeterColors {
  const style = getComputedStyle(element);
  const read = (token: string) => style.getPropertyValue(token).trim();
  return {
    ok: read(TOKENS.ok),
    warn: read(TOKENS.warn),
    clip: read(TOKENS.clip),
  };
}
