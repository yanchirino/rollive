import { CircleDot, MonitorSmartphone, Radio } from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { SetupKind } from '$src/shared/bindings/SetupKind';
import { t } from '$src/shared/i18n/translator.svelte';
import type { MessageKey } from '$src/shared/i18n/types';

interface SetupKindInfo {
  label: MessageKey;
  icon: LucideIcon;
}

export const setupKinds: Record<SetupKind, SetupKindInfo> = {
  stream: { label: 'setups.kind.stream', icon: Radio },
  record: { label: 'setups.kind.record', icon: CircleDot },
  call: { label: 'setups.kind.call', icon: MonitorSmartphone },
};

/** Segmented options for choosing a setup kind. */
export function setupKindOptions(): { value: SetupKind; label: string; icon: LucideIcon }[] {
  return (Object.keys(setupKinds) as SetupKind[]).map((value) => ({
    value,
    label: t(setupKinds[value].label),
    icon: setupKinds[value].icon,
  }));
}

/** Destinations only make sense while streaming. */
export function isStreaming(kind: SetupKind): boolean {
  return kind === 'stream';
}

/** Remote guests are supported in streaming and recording setups. */
export function supportsGuests(kind: SetupKind): boolean {
  return kind !== 'call';
}
