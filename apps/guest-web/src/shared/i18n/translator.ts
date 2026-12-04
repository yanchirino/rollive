import { en } from './en';
import { es } from './es';
import type { Dictionary, MessageKey } from './types';

const SPANISH = 'es';

/** Guests see Spanish when their browser prefers it, English otherwise. */
export function dictionaryFor(language: string): Dictionary {
  return language.toLowerCase().startsWith(SPANISH) ? es : en;
}

export const locale = navigator.language;

const dictionary = dictionaryFor(locale);

export function t(key: MessageKey): string {
  return dictionary[key];
}
