import type { GuestSettings } from '$src/shared/bindings/GuestSettings';
import { t } from '$src/shared/i18n/translator.svelte';
import { inSlot } from './guestsStore.svelte';

const GUEST_SLOTS: GuestSettings['slots']['length'] = 6;

/** Every slot with whoever fills it now, for picking the guest a source shows. */
export function guestSlots(): { value: number; label: string }[] {
  return Array.from({ length: GUEST_SLOTS }, (_, i) => {
    const slot = i + 1;
    const who = inSlot(slot)?.name ?? t('guests.free');
    return { value: slot, label: `${t('guests.slot', { slot })} · ${who}` };
  });
}
