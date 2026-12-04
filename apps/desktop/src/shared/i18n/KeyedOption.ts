import type { MessageKey } from './types';

/** A choice whose label is still a translation key. */
export interface KeyedOption<T> {
  value: T;
  label: MessageKey;
}
