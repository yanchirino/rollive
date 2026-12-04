import type { Destination } from '$src/shared/bindings/Destination';

/** Unsaved destination edits; keys typed in this session reach the keychain only on apply. */
export interface AccountsDraft {
  destinations: Destination[];
  keys: Record<string, string>;
}
