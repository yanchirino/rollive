import type { ExtensionKind } from '$src/shared/bindings/ExtensionKind';
import type { MessageKey } from '$src/shared/i18n/types';

export const extensionKindLabels: Record<ExtensionKind['type'], MessageKey> = {
  source: 'extensions.source',
  filter: 'extensions.filter',
};
