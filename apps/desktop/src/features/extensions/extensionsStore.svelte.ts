import type { ExtensionKind } from '$src/shared/bindings/ExtensionKind';
import type { Manifest } from '$src/shared/bindings/Manifest';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { prefs } from '../settings/prefs/prefsStore.svelte';

export const installed = $state<{ list: Manifest[] }>({ list: [] });

export async function loadExtensions(): Promise<void> {
  installed.list = await call(Command.Extensions, {});
}

export function findExtension(id: string): Manifest | undefined {
  return installed.list.find((m) => m.id === id);
}

/** Installed extensions of `type` the user has not switched off. */
export function enabledExtensions(type: ExtensionKind['type']): Manifest[] {
  const off = prefs.value?.disabledExtensions ?? [];
  return installed.list.filter((m) => m.kind.type === type && !off.includes(m.id));
}
