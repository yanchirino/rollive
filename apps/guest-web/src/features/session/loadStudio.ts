import type { StudioInfo } from '$src/bindings/StudioInfo';
import { STUDIO_PATH } from './STUDIO_PATH';

/** The studio's name, or an empty one when the server cannot be asked. */
export async function loadStudio(): Promise<StudioInfo> {
  try {
    const response = await fetch(STUDIO_PATH);
    const body = (await response.json()) as Partial<StudioInfo>;
    return { name: typeof body.name === 'string' ? body.name : '' };
  } catch {
    return { name: '' };
  }
}
