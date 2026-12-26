import type { SceneCollection } from '$src/shared/bindings/SceneCollection';

/** Whether a take would change what either canvas has on air. */
export function isCued({ program, preview, vertical }: SceneCollection): boolean {
  const cued = (on: { program: string; preview: string | null }) =>
    on.preview !== null && on.preview !== on.program;
  return (
    cued({ program, preview }) || (vertical !== undefined && vertical !== null && cued(vertical))
  );
}
