import type { PagePermission } from '$src/shared/bindings/PagePermission';
import type { MessageKey } from '$src/shared/i18n/types';

/** What a page may ask the studio for, from nothing to everything. */
export const pagePermissions: readonly { value: PagePermission; label: MessageKey }[] = [
  { value: 'none', label: 'browser.permission.none' },
  { value: 'readStatus', label: 'browser.permission.readStatus' },
  { value: 'readUser', label: 'browser.permission.readUser' },
  { value: 'basic', label: 'browser.permission.basic' },
  { value: 'advanced', label: 'browser.permission.advanced' },
  { value: 'full', label: 'browser.permission.full' },
];
