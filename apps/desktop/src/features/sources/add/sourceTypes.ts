import {
  AppWindow,
  Camera,
  Clapperboard,
  Droplet,
  Film,
  Speaker,
  Globe,
  Headphones,
  Image,
  Images,
  MessageSquare,
  MessageSquareQuote,
  Mic,
  Monitor,
  Type,
  UserPlus,
  Volume2,
} from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { MessageKey } from '$src/shared/i18n/types';
import { SourceCategory } from './SourceCategory';
import type { SourceTypeId } from './SourceTypeId';

/** A choice in the add-source grid; several choices may map to the same source kind. */
export interface SourceTypeOption {
  id: SourceTypeId;
  label: MessageKey;
  description: MessageKey;
  icon: LucideIcon;
  category: SourceCategory;
}

export const sourceTypes: readonly SourceTypeOption[] = [
  {
    id: 'display',
    label: 'add.display',
    description: 'add.display.desc',
    icon: Monitor,
    category: SourceCategory.Capture,
  },
  {
    id: 'window',
    label: 'add.window',
    description: 'add.window.desc',
    icon: AppWindow,
    category: SourceCategory.Capture,
  },
  {
    id: 'camera',
    label: 'add.camera',
    description: 'add.camera.desc',
    icon: Camera,
    category: SourceCategory.Video,
  },
  {
    id: 'audioInput',
    label: 'add.audioInput',
    description: 'add.audioInput.desc',
    icon: Mic,
    category: SourceCategory.Audio,
  },
  {
    id: 'audioOutput',
    label: 'add.audioOutput',
    description: 'add.audioOutput.desc',
    icon: Volume2,
    category: SourceCategory.Audio,
  },
  {
    id: 'audioDeviceOutput',
    label: 'add.audioDeviceOutput',
    description: 'add.audioDeviceOutput.desc',
    icon: Speaker,
    category: SourceCategory.Audio,
  },
  {
    id: 'appAudio',
    label: 'add.appAudio',
    description: 'add.appAudio.desc',
    icon: Headphones,
    category: SourceCategory.Audio,
  },
  {
    id: 'image',
    label: 'add.image',
    description: 'add.image.desc',
    icon: Image,
    category: SourceCategory.Media,
  },
  {
    id: 'slideshow',
    label: 'add.slideshow',
    description: 'add.slideshow.desc',
    icon: Images,
    category: SourceCategory.Media,
  },
  {
    id: 'media',
    label: 'add.media',
    description: 'add.media.desc',
    icon: Film,
    category: SourceCategory.Media,
  },
  {
    id: 'text',
    label: 'add.text',
    description: 'add.text.desc',
    icon: Type,
    category: SourceCategory.Graphics,
  },
  {
    id: 'color',
    label: 'add.color',
    description: 'add.color.desc',
    icon: Droplet,
    category: SourceCategory.Graphics,
  },
  {
    id: 'chat',
    label: 'add.chat',
    description: 'add.chat.desc',
    icon: MessageSquare,
    category: SourceCategory.Graphics,
  },
  {
    id: 'featuredMessage',
    label: 'add.featuredMessage',
    description: 'add.featuredMessage.desc',
    icon: MessageSquareQuote,
    category: SourceCategory.Graphics,
  },
  {
    id: 'browser',
    label: 'add.browser',
    description: 'add.browser.desc',
    icon: Globe,
    category: SourceCategory.Network,
  },
  {
    id: 'remoteGuest',
    label: 'add.remoteGuest',
    description: 'add.remoteGuest.desc',
    icon: UserPlus,
    category: SourceCategory.Network,
  },
  {
    id: 'scene',
    label: 'add.scene',
    description: 'add.scene.desc',
    icon: Clapperboard,
    category: SourceCategory.Organization,
  },
];

export const categoryLabels: Record<SourceCategory, MessageKey> = {
  all: 'add.cat.all',
  capture: 'add.cat.capture',
  video: 'add.cat.video',
  audio: 'add.cat.audio',
  media: 'add.cat.media',
  graphics: 'add.cat.graphics',
  network: 'add.cat.network',
  organization: 'add.cat.organization',
};
