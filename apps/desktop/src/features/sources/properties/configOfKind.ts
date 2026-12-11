import type { SourceKind } from '$src/shared/bindings/SourceKind';
import { DEFAULT_CONFIG, type SourceConfig } from '../add/SourceConfig';

/** The form values that rebuild `kind`, the inverse of `buildKind`. */
export function configOfKind(kind: SourceKind): SourceConfig {
  const c = structuredClone(DEFAULT_CONFIG);
  switch (kind.type) {
    case 'display':
      return {
        ...c,
        captureMethod: 'display',
        deviceId: kind.displayId,
        showCursor: kind.showCursor,
        hideRollive: kind.hideRollive,
      };
    case 'window':
      return {
        ...c,
        captureMethod: 'window',
        deviceId: kind.windowId,
        showCursor: kind.showCursor,
        showHidden: kind.showHidden,
        showEmptyNames: kind.showEmptyNames,
      };
    case 'application':
      return {
        ...c,
        captureMethod: 'application',
        deviceId: kind.displayId,
        app: kind.bundleId,
        showCursor: kind.showCursor,
        showHidden: kind.showHidden,
      };
    case 'game':
      return { ...c, captureMethod: 'window', deviceId: kind.windowId };
    case 'camera':
      return {
        ...c,
        deviceId: kind.deviceId,
        cameraFormat: kind.format,
        buffering: kind.buffering,
      };
    case 'audioInput':
    case 'audioDeviceOutput':
      return {
        ...c,
        deviceId: kind.deviceId,
        downmix: kind.downmix,
        channelMap: kind.channelMap,
      };
    case 'audioOutput':
      return { ...c, app: kind.app ?? '' };
    case 'image':
      return { ...c, image: kind };
    case 'slideshow':
      return { ...c, slideshow: kind };
    case 'media':
      return { ...c, media: kind };
    case 'text':
      return { ...c, textSource: kind };
    case 'color':
      return { ...c, rgba: kind.rgba, width: kind.width, height: kind.height };
    case 'browser':
      return { ...c, browser: kind };
    case 'chat':
      return { ...c, chatOverlay: kind };
    case 'featuredMessage':
      return { ...c, featured: kind };
    case 'remoteGuest':
      return { ...c, slot: kind.slot };
    case 'scene':
    case 'group':
      return { ...c, scene: kind.scene };
    case 'extension':
      return { ...c, extension: { extension: kind.extension, properties: kind.properties } };
  }
}
