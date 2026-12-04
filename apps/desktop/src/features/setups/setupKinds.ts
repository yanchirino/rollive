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

/** Chat and destinations only make sense while streaming. */
export function isStreaming(kind: SetupKind): boolean {
  return kind === 'stream';
}

/** A call feeds another app through the virtual camera, so the studio side panel has no use. */
export function hasSidePanel(kind: SetupKind): boolean {
  return kind !== 'call';
}
