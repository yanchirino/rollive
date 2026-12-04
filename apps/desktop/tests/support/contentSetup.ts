import {
  BROWSER_DEFAULTS,
  MEDIA_DEFAULTS,
  SLIDESHOW_DEFAULTS,
} from '$src/features/sources/add/CONTENT_SOURCE_DEFAULTS';
import type { Setup } from '$src/shared/bindings/Setup';
import { richSetup } from './collection';
import { FULL_FRAME } from './fullFrame';
import { sceneItem } from './sceneItem';
import { source } from './source';

/** `richSetup` plus a media file, a slideshow and a web page in the first scene. */
export function contentSetup(): Setup {
  const base = richSetup();
  const sources = [
    source('clip', 'Intro', {
      type: 'media',
      ...MEDIA_DEFAULTS,
      input: { type: 'localFile', path: '/intro.mp4' },
    }),
    source('slides', 'Diapositivas', {
      type: 'slideshow',
      ...SLIDESHOW_DEFAULTS,
      files: ['/a.png', '/b.png'],
    }),
    source('page', 'Alertas', {
      type: 'browser',
      ...BROWSER_DEFAULTS,
      input: { type: 'url', url: 'https://alertas.local' },
    }),
  ];
  const [first, ...rest] = base.scenes.scenes;
  if (!first) return base;
  return {
    ...base,
    scenes: {
      ...base.scenes,
      sources: [...base.scenes.sources, ...sources],
      scenes: [
        {
          ...first,
          items: [...first.items, ...sources.map((s) => sceneItem(s.id, FULL_FRAME))],
        },
        ...rest,
      ],
    },
  };
}
