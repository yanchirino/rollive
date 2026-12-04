/** Focuses `node` as it mounts when `enabled`. */
export function focusOnMount(node: HTMLElement, enabled: boolean): void {
  if (enabled) node.focus();
}
