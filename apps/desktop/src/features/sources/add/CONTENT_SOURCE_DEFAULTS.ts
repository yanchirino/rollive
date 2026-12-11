import type { ChatOverlaySettings } from '$src/shared/bindings/ChatOverlaySettings';
import type { FeaturedSettings } from '$src/shared/bindings/FeaturedSettings';
import type { BrowserSettings } from '$src/shared/bindings/BrowserSettings';
import type { ImageSettings } from '$src/shared/bindings/ImageSettings';
import type { MediaInput } from '$src/shared/bindings/MediaInput';
import type { MediaSettings } from '$src/shared/bindings/MediaSettings';
import type { SlideshowSettings } from '$src/shared/bindings/SlideshowSettings';
import type { TextSettings } from '$src/shared/bindings/TextSettings';

const WHITE = 0xffffffff;
/** An empty face draws with the system's default family. */
const SYSTEM_FACE = '';

export const NETWORK_INPUT_DEFAULTS: Extract<MediaInput, { type: 'network' }> = {
  type: 'network',
  url: '',
  format: '',
  bufferingMb: 2,
  reconnectDelaySec: 10,
  seekable: false,
  ffmpegOptions: '',
};

export const MEDIA_DEFAULTS: MediaSettings = {
  input: { type: 'localFile', path: '' },
  looped: false,
  restartOnActivate: true,
  clearOnMediaEnd: true,
  closeWhenInactive: false,
  hwDecode: false,
  speedPercent: 100,
  colorRange: 'auto',
  linearAlpha: false,
};

export const SLIDESHOW_DEFAULTS: SlideshowSettings = {
  files: [],
  transition: 'fade',
  slideTimeMs: 2000,
  transitionMs: 700,
  mode: 'auto',
  playback: 'loop',
  hideWhenDone: false,
  width: 1920,
  height: 1080,
  behavior: 'alwaysPlay',
};

export const BROWSER_DEFAULTS: BrowserSettings = {
  input: { type: 'url', url: '' },
  width: 800,
  height: 600,
  fps: 30,
  customFps: false,
  css: 'body { background-color: rgba(0, 0, 0, 0); margin: 0px auto; overflow: hidden; }',
  shutdownWhenHidden: false,
  refreshWhenActive: false,
  rerouteAudio: false,
  pagePermissions: 'readStatus',
};

export const TEXT_DEFAULTS: TextSettings = {
  input: { type: 'manual', text: '' },
  font: { face: SYSTEM_FACE, style: 'Regular', size: 256 },
  color1: WHITE,
  color2: WHITE,
  outline: false,
  dropShadow: false,
  customWidth: 0,
  wordWrap: false,
  logMode: false,
  logLines: 6,
  antialiasing: true,
};

export const IMAGE_DEFAULTS: ImageSettings = {
  path: '',
  unloadWhenHidden: false,
  linearAlpha: false,
};

export const CHAT_OVERLAY_DEFAULTS: ChatOverlaySettings = {
  style: 'panel',
  platforms: ['twitch', 'youtube', 'kick'],
  maxLines: 50,
  fadeS: 0,
  background: 0x0b0d1061,
  font: { face: SYSTEM_FACE, style: 'Regular', size: 13 },
  width: 400,
  height: 600,
};

export const FEATURED_DEFAULTS: FeaturedSettings = {
  style: 'banner',
  accent: 0x00aeffff,
  font: { face: SYSTEM_FACE, style: 'Regular', size: 18 },
  width: 800,
  height: 160,
};
