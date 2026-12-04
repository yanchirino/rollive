import { PERCENT } from '$src/shared/units/units';

/** «C» when centered, otherwise the side and how far: «I 30», «D 100». */
export function balanceLabel(balance: number, left: string, right: string, center: string): string {
  const amount = Math.round(Math.abs(balance) * PERCENT);
  if (amount === 0) return center;
  return `${balance < 0 ? left : right} ${amount}`;
}
