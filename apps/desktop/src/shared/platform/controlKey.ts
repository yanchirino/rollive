import { isMac } from './isMac';

/** The platform's control modifier: ⌘ on macOS, Ctrl elsewhere. */
export function controlKey(event: Pick<MouseEvent, 'metaKey' | 'ctrlKey'>): boolean {
  return isMac() ? event.metaKey : event.ctrlKey;
}
