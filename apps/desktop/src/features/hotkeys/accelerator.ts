const MODIFIER_KEYS = ['Meta', 'Control', 'Shift', 'Alt'];
const PRIMARY = 'CmdOrCtrl';
const SHIFT = 'Shift';
const ALT = 'Alt';
const SPACE = 'Space';
const SEPARATOR = '+';

/** The modifiers held during `event`, in accelerator order. */
export function modifiersOf(event: KeyboardEvent): string[] {
  return [
    ...(event.metaKey || event.ctrlKey ? [PRIMARY] : []),
    ...(event.shiftKey ? [SHIFT] : []),
    ...(event.altKey ? [ALT] : []),
  ];
}

/** Tauri accelerator for `event`, or `null` while only modifiers are held. */
export function acceleratorOf(event: KeyboardEvent): string | null {
  if (MODIFIER_KEYS.includes(event.key)) return null;
  // `code` keeps the physical key, so ⌥M stays "M" instead of "µ".
  const key = event.code.startsWith('Key')
    ? event.code.slice(3)
    : event.code.startsWith('Digit')
      ? event.code.slice(5)
      : event.code === SPACE
        ? SPACE
        : event.key.length === 1
          ? event.key.toUpperCase()
          : event.key;
  return [...modifiersOf(event), key].join(SEPARATOR);
}

const SYMBOLS: Record<string, string> = { [PRIMARY]: '⌘', [SHIFT]: '⇧', [ALT]: '⌥' };

/** Key caps to show for `keys`. */
export function keyCaps(keys: string): string[] {
  return keys.split(SEPARATOR).map((part) => SYMBOLS[part] ?? part);
}
