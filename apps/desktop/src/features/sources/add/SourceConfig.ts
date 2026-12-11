import type { ChatOverlaySettings } from '$src/shared/bindings/ChatOverlaySettings';
import type { FeaturedSettings } from '$src/shared/bindings/FeaturedSettings';
import type { BrowserSettings } from '$src/shared/bindings/BrowserSettings';
import type { ExtensionConfig } from '$src/shared/bindings/ExtensionConfig';
import type { CameraFormat } from '$src/shared/bindings/CameraFormat';
import type { ImageSettings } from '$src/shared/bindings/ImageSettings';
import type { MediaSettings } from '$src/shared/bindings/MediaSettings';
import type { SlideshowSettings } from '$src/shared/bindings/SlideshowSettings';
import type { TextSettings } from '$src/shared/bindings/TextSettings';
import type { CaptureMethod } from './CaptureMethod';
import {
  BROWSER_DEFAULTS,
  CHAT_OVERLAY_DEFAULTS,
  FEATURED_DEFAULTS,
  IMAGE_DEFAULTS,
  MEDIA_DEFAULTS,
  SLIDESHOW_DEFAULTS,
  TEXT_DEFAULTS,
} from './CONTENT_SOURCE_DEFAULTS';

/** Editable settings of the source being created, shared by every type's form. */
export interface SourceConfig {
  deviceId: string;
  cameraFormat: CameraFormat;
  buffering: boolean;
  captureMethod: CaptureMethod;
  showCursor: boolean;
  hideRollive: boolean;
  showHidden: boolean;
  showEmptyNames: boolean;
  downmix: boolean;
  channelMap: number[];
  rgba: number;
  width: number;
  height: number;
  scene: string;
  app: string;
  slot: number;
  media: MediaSettings;
  slideshow: SlideshowSettings;
  browser: BrowserSettings;
  textSource: TextSettings;
  image: ImageSettings;
  extension: ExtensionConfig;
  chatOverlay: ChatOverlaySettings;
  featured: FeaturedSettings;
}

export const DEFAULT_CONFIG: SourceConfig = {
  deviceId: '',
  cameraFormat: { type: 'preset', preset: 'high' },
  buffering: true,
  captureMethod: 'display',
  showCursor: true,
  hideRollive: true,
  showHidden: false,
  showEmptyNames: false,
  downmix: true,
  channelMap: [],
  rgba: 0xffffffff,
  width: 1920,
  height: 1080,
  scene: '',
  app: '',
  slot: 1,
  media: MEDIA_DEFAULTS,
  slideshow: SLIDESHOW_DEFAULTS,
  browser: BROWSER_DEFAULTS,
  textSource: TEXT_DEFAULTS,
  image: IMAGE_DEFAULTS,
  extension: { extension: '', properties: {} },
  chatOverlay: CHAT_OVERLAY_DEFAULTS,
  featured: FEATURED_DEFAULTS,
};
