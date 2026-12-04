const MAX_SHORTCUT = 9;

/** ⌘1…⌘9 follow list position; later scenes have no shortcut. */
export function sceneShortcut(index: number): string | null {
  return index < MAX_SHORTCUT ? `⌘${index + 1}` : null;
}
