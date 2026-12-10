import { operate } from '$src/shared/ipc/operate';
import type { SourceId } from '$src/shared/bindings/SourceId';
import type { Push } from '$src/shared/bindings/Push';

/** Tells the audio engine a push-to-talk or push-to-mute key went down or up. */
export function setPush(push: Push, source: SourceId | null, held: boolean): Promise<null> {
  return operate('set_push', { push, source, held });
}
