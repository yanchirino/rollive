import {
  AppWindow,
  Camera,
  Clapperboard,
  Gamepad2,
  LayoutGrid,
  Speaker,
  Globe,
  Group,
  Image,
  Images,
  MessageSquare,
  MessageSquareQuote,
  Mic,
  Monitor,
  Palette,
  Type,
  UserRound,
  Volume2,
  Film,
  Puzzle,
} from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { SourceKind } from '$src/shared/bindings/SourceKind';

const icons: Record<SourceKind['type'], LucideIcon> = {
  color: Palette,
  image: Image,
  text: Type,
  display: Monitor,
  window: AppWindow,
  game: Gamepad2,
  application: LayoutGrid,
  audioDeviceOutput: Speaker,
  camera: Camera,
  audioInput: Mic,
  audioOutput: Volume2,
  media: Film,
  slideshow: Images,
  browser: Globe,
  chat: MessageSquare,
  featuredMessage: MessageSquareQuote,
  scene: Clapperboard,
  group: Group,
  remoteGuest: UserRound,
  extension: Puzzle,
};

export function sourceIcon(kind: SourceKind): LucideIcon {
  return icons[kind.type];
}
