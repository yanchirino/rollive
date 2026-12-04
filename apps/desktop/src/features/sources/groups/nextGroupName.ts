import type { Source } from '$src/shared/bindings/Source';
import { t } from '$src/shared/i18n/translator.svelte';

/** The first «Group N» no source is called yet. */
export function nextGroupName(sources: readonly Source[]): string {
  const taken = new Set(sources.map((s) => s.name));
  let n = 1;
  while (taken.has(t('sources.groupName', { n }))) n += 1;
  return t('sources.groupName', { n });
}
