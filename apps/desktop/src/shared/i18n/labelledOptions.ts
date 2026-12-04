import type { KeyedOption } from './KeyedOption';
import { t } from './translator.svelte';
import type { MessageKey } from './types';

/** Select options with translated labels, from a list or a value → key record, in order. */
export function labelledOptions<T>(
  options: readonly KeyedOption<T>[],
): { value: T; label: string }[];
export function labelledOptions<T extends string>(
  labels: Record<T, MessageKey>,
): { value: T; label: string }[];
export function labelledOptions<T>(
  source: readonly KeyedOption<T>[] | Record<string, MessageKey>,
): { value: T | string; label: string }[] {
  const options: readonly KeyedOption<T | string>[] = isList(source)
    ? source
    : Object.entries(source).map(([value, label]) => ({ value, label }));
  return options.map((o) => ({ value: o.value, label: t(o.label) }));
}

function isList<T>(
  source: readonly KeyedOption<T>[] | Record<string, MessageKey>,
): source is readonly KeyedOption<T>[] {
  return Array.isArray(source);
}
