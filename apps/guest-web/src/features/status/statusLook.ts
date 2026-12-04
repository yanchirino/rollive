import {
  DoorOpen,
  Lock,
  PhoneOff,
  RefreshCw,
  Users,
  VideoOff,
  X,
  type LucideIcon,
} from '@lucide/svelte';
import type { MessageKey } from '$src/shared/i18n/types';
import { StatusKind } from './StatusKind';

export const StatusTone = {
  Neutral: 'neutral',
  Warning: 'warning',
  Danger: 'danger',
} as const;

export type StatusTone = (typeof StatusTone)[keyof typeof StatusTone];

interface StatusLook {
  icon: LucideIcon;
  tone: StatusTone;
  title: MessageKey;
  detail?: MessageKey;
}

export const statusLook: Record<StatusKind, StatusLook> = {
  [StatusKind.Reconnecting]: {
    icon: RefreshCw,
    tone: StatusTone.Warning,
    title: 'status.reconnecting',
  },
  [StatusKind.Denied]: { icon: X, tone: StatusTone.Danger, title: 'status.denied' },
  [StatusKind.Removed]: { icon: PhoneOff, tone: StatusTone.Neutral, title: 'status.removed' },
  [StatusKind.Full]: { icon: Users, tone: StatusTone.Warning, title: 'status.full' },
  [StatusKind.Left]: { icon: DoorOpen, tone: StatusTone.Neutral, title: 'status.left' },
  [StatusKind.NoMedia]: {
    icon: VideoOff,
    tone: StatusTone.Warning,
    title: 'status.noMedia',
    detail: 'status.noMediaHelp',
  },
  [StatusKind.Insecure]: { icon: Lock, tone: StatusTone.Warning, title: 'status.insecure' },
};
