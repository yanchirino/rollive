import type { LinkState } from '$src/shared/bindings/LinkState';
import type { MessageKey } from '$src/shared/i18n/types';

export type LinkTone = 'success' | 'warning' | 'danger' | 'muted';

/** Status dot colour and label for each destination state. */
export const linkTone: Record<LinkState, { tone: LinkTone; label: MessageKey }> = {
  connecting: { tone: 'muted', label: 'link.connecting' },
  live: { tone: 'success', label: 'link.live' },
  reconnecting: { tone: 'warning', label: 'link.reconnecting' },
  failed: { tone: 'danger', label: 'link.failed' },
};
