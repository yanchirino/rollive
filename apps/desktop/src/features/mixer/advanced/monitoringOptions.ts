import type { Monitoring } from '$src/shared/bindings/Monitoring';
import type { MessageKey } from '$src/shared/i18n/types';

export const monitoringOptions: readonly { value: Monitoring; label: MessageKey }[] = [
  { value: 'off', label: 'audio.monitoring.off' },
  { value: 'monitorOnly', label: 'audio.monitoring.monitorOnly' },
  { value: 'monitorAndOutput', label: 'audio.monitoring.monitorAndOutput' },
];
