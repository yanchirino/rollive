import type { SourceConfig } from './SourceConfig';
import type { SourceTypeId } from './SourceTypeId';

const WEB_URL = /^https?:\/\/.+/;

/** Whether `c` has everything `type` needs to be created. */
export function isComplete(type: SourceTypeId, c: SourceConfig): boolean {
  switch (type) {
    case 'display':
    case 'window':
      if (c.captureMethod === 'application') return c.app !== '';
      return c.captureMethod === 'display' || c.deviceId !== '';
    case 'appAudio':
      return c.app !== '';
    case 'image':
      return c.image.path !== '';
    case 'media':
      return c.media.input.type === 'network'
        ? c.media.input.url.trim() !== ''
        : c.media.input.path !== '';
    case 'slideshow':
      return c.slideshow.files.length > 0;
    case 'text':
      return c.textSource.input.type === 'file'
        ? c.textSource.input.path !== ''
        : c.textSource.input.text.trim() !== '';
    case 'browser':
      return c.browser.input.type === 'localFile'
        ? c.browser.input.path !== ''
        : WEB_URL.test(c.browser.input.url);
    case 'scene':
      return c.scene !== '';
    case 'extension':
      return c.extension.extension !== '';
    default:
      return true;
  }
}
