import type { ProResVariant } from '$src/shared/bindings/ProResVariant';

export const PRORES_VARIANT_NAMES: Record<ProResVariant, string> = {
  proxy: 'Proxy',
  lt: 'LT',
  standard: '422',
  hq: '422 HQ',
  p4444: '4444',
  p4444Xq: '4444 XQ',
};
