const MAC_PLATFORM = /mac/i;

export function isMac(): boolean {
  return MAC_PLATFORM.test(navigator.platform);
}
