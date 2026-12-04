import type { es } from './es';

export type MessageKey = keyof typeof es;
export type Dictionary = Record<MessageKey, string>;
export type Locale = 'es' | 'en';
