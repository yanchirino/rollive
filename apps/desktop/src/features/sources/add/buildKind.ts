import type { SourceKind } from '$src/shared/bindings/SourceKind';
import type { SourceConfig } from './SourceConfig';
import type { SourceTypeId } from './SourceTypeId';

export function buildKind(type: SourceTypeId, c: SourceConfig): SourceKind {
  switch (type) {
    case 'display':
    case 'window':
      return screenKind(c);
    case 'camera':
      return {
        type: 'camera',
        deviceId: c.deviceId,
        format: c.cameraFormat,
        buffering: c.buffering,
      };
    case 'audioInput':
      return {
        type: 'audioInput',
        deviceId: c.deviceId,
        downmix: c.downmix,
        channelMap: c.channelMap,
      };
    case 'audioDeviceOutput':
      return {
        type: 'audioDeviceOutput',
        deviceId: c.deviceId,
        downmix: c.downmix,
        channelMap: c.channelMap,
      };
    case 'audioOutput':
      return { type: 'audioOutput', app: null };
    case 'appAudio':
      return { type: 'audioOutput', app: c.app };
    case 'image':
      return { type: 'image', ...c.image };
    case 'slideshow':
      return { type: 'slideshow', ...c.slideshow };
    case 'media':
      return { type: 'media', ...c.media };
    case 'text':
      return { type: 'text', ...c.textSource };
    case 'color':
      return { type: 'color', rgba: c.rgba, width: c.width, height: c.height };
    case 'browser':
      return { type: 'browser', ...c.browser };
    case 'chat':
      return { type: 'chat', ...c.chatOverlay };
    case 'featuredMessage':
      return { type: 'featuredMessage', ...c.featured };
    case 'remoteGuest':
      return { type: 'remoteGuest', slot: c.slot, followsGuest: true };
    case 'scene':
      return { type: 'scene', scene: c.scene };
    case 'extension':
      return { type: 'extension', ...c.extension };
  }
}

function screenKind(c: SourceConfig): SourceKind {
  switch (c.captureMethod) {
    case 'display':
      return {
        type: 'display',
        displayId: c.deviceId,
        showCursor: c.showCursor,
        hideRollive: c.hideRollive,
      };
    case 'window':
      return {
        type: 'window',
        windowId: c.deviceId,
        showCursor: c.showCursor,
        showHidden: c.showHidden,
        showEmptyNames: c.showEmptyNames,
      };
    case 'application':
      return {
        type: 'application',
        displayId: c.deviceId,
        bundleId: c.app,
        showCursor: c.showCursor,
        showHidden: c.showHidden,
      };
  }
}
