import type { PlacedItem } from '$src/shared/bindings/PlacedItem';
import type { Source } from '$src/shared/bindings/Source';
import type { Transform } from '$src/shared/bindings/Transform';
import { roleOf, type Slot } from './sceneTemplates';
import { boxTransform } from '../../transform/boxTransform';
import type { Size } from '../../transform/Size';

function box(slot: Omit<Slot, 'role'>, canvas: Size): Transform {
  return boxTransform(
    slot.x * canvas.width,
    slot.y * canvas.height,
    slot.width * canvas.width,
    slot.height * canvas.height,
  );
}

/** Fills the template's slots with matching sources; the rest go full size underneath. */
export function placeSources(
  slots: readonly Slot[],
  sources: readonly Source[],
  canvas: Size,
): PlacedItem[] {
  const free = [...sources];
  const placed: PlacedItem[] = [];
  for (const slot of slots) {
    const index = free.findIndex((s) => roleOf(s.kind) === slot.role);
    const [source] = index >= 0 ? free.splice(index, 1) : [];
    if (source) placed.push({ source: source.id, transform: box(slot, canvas) });
  }
  const full = box({ x: 0, y: 0, width: 1, height: 1 }, canvas);
  return [...free.map((s) => ({ source: s.id, transform: full })), ...placed];
}

/** Sources a template suggests: one per slot role, plus every microphone. */
export function suggested(slots: readonly Slot[], sources: readonly Source[]): string[] {
  const picked = new Set<string>();
  for (const slot of slots) {
    const match = sources.find((s) => roleOf(s.kind) === slot.role && !picked.has(s.id));
    if (match) picked.add(match.id);
  }
  for (const s of sources) if (s.kind.type === 'audioInput') picked.add(s.id);
  return [...picked];
}
