import { devices } from '../devices/devices.svelte';
import { EndReason } from '../session/EndReason';
import { SessionPhase } from '../session/SessionPhase';
import { session } from '../session/session.svelte';
import { StatusKind } from './StatusKind';

const ENDED: Record<EndReason, StatusKind> = {
  [EndReason.Left]: StatusKind.Left,
  [EndReason.Denied]: StatusKind.Denied,
  [EndReason.Removed]: StatusKind.Removed,
};

/** The state page to show instead of the normal flow, if any. */
export function statusFor(): StatusKind | null {
  switch (session.phase) {
    case SessionPhase.Reconnecting:
      return StatusKind.Reconnecting;
    case SessionPhase.Ended:
      return ENDED[session.end];
    case SessionPhase.Form:
      if (session.refused === 'full') return StatusKind.Full;
      if (devices.noMedia) return window.isSecureContext ? StatusKind.NoMedia : StatusKind.Insecure;
      return null;
    default:
      return null;
  }
}
