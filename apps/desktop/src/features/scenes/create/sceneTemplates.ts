import type { SourceKind } from '$src/shared/bindings/SourceKind';
import type { MessageKey } from '$src/shared/i18n/types';
import { SceneTemplate } from './SceneTemplate';

type Role = 'person' | 'screen';

/** A box in canvas fractions, filled by the first chosen source of `role`. */
export interface Slot {
  role: Role;
  x: number;
  y: number;
  width: number;
  height: number;
}

const FULL = { x: 0, y: 0, width: 1, height: 1 };

export const sceneTemplates: readonly { id: SceneTemplate; label: MessageKey; slots: Slot[] }[] = [
  { id: SceneTemplate.Empty, label: 'newScene.empty', slots: [] },
  {
    id: SceneTemplate.FullCamera,
    label: 'newScene.fullCamera',
    slots: [{ role: 'person', ...FULL }],
  },
  {
    id: SceneTemplate.TwoPeople,
    label: 'newScene.twoPeople',
    slots: [
      { role: 'person', x: 0.03, y: 0.17, width: 0.455, height: 0.66 },
      { role: 'person', x: 0.515, y: 0.17, width: 0.455, height: 0.66 },
    ],
  },
  {
    id: SceneTemplate.ScreenCamera,
    label: 'newScene.screenCamera',
    slots: [
      { role: 'screen', ...FULL },
      { role: 'person', x: 0.72, y: 0.7, width: 0.25, height: 0.25 },
    ],
  },
  {
    id: SceneTemplate.ScreenOnly,
    label: 'newScene.screenOnly',
    slots: [{ role: 'screen', ...FULL }],
  },
];

const ROLES: Partial<Record<SourceKind['type'], Role>> = {
  camera: 'person',
  remoteGuest: 'person',
  display: 'screen',
  window: 'screen',
  game: 'screen',
};

export function roleOf(kind: SourceKind): Role | null {
  return ROLES[kind.type] ?? null;
}
