import { en } from './en';
import { es } from './es';
import type { Dictionary, Locale, MessageKey } from './types';

const dictionaries: Record<Locale, Dictionary> = { es, en };
const state = $state({ locale: 'es' as Locale });

export function setLocale(locale: Locale): void {
  state.locale = locale;
}

export function locale(): Locale {
  return state.locale;
}

export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  return dictionaries[state.locale][key].replace(/\{(\w+)\}/g, (_, name: string) =>
    String(params[name] ?? `{${name}}`),
  );
}
