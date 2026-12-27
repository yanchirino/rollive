import type { Setup } from '$src/shared/bindings/Setup';
import { setup } from './fixtures';
import { FULL_FRAME } from './fullFrame';
import { sceneItem } from './sceneItem';
import { source } from './source';

/** A setup with three scenes and two sources in the first scene. */
export function richSetup(): Setup {
  const base = setup('Podcast');
  const ids = ['s1', 's2', 's3'];
  return {
    ...base,
    scenes: {
      program: 's1',
      preview: 's2',
      sources: [
        source('cam', 'Cámara', {
          type: 'camera',
          deviceId: '',
          format: { type: 'preset', preset: 'high' },
          buffering: true,
        }),
        source('mic', 'Micrófono', {
          type: 'audioInput',
          deviceId: '',
          downmix: true,
          channelMap: [],
        }),
      ],
      scenes: ids.map((id, i) => ({
        id,
        name: ['Conversación', 'Pantalla', 'Pausa'][i] ?? id,
        kind: 'scene' as const,
        items:
          i === 0
            ? [
                sceneItem('cam', FULL_FRAME),
                sceneItem('mic', FULL_FRAME, { visible: false, locked: true }),
              ]
            : [],
      })),
    },
  };
}

/** The same setup with a linked vertical canvas and a counterpart for two of its scenes. */
export function verticalSetup(linked = true): Setup {
  const base = richSetup();
  const scenes = ['Conversación', 'Pantalla'].map((name, i) => ({
    id: `v${i + 1}`,
    name,
    kind: 'vertical' as const,
    items: i === 0 ? [sceneItem('cam', FULL_FRAME)] : [],
  }));
  return {
    ...base,
    scenes: {
      ...base.scenes,
      scenes: [...base.scenes.scenes, ...scenes],
      vertical: { width: 1080, height: 1920, program: 'v1', preview: 'v2', linked },
    },
  };
}
