import type { SourceId } from '$src/shared/bindings/SourceId';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import type { Push } from '$src/shared/bindings/Push';

/** Tells the audio engine a push-to-talk or push-to-mute key went down or up. */
export function setPush(push: Push, source: SourceId | null, held: boolean): Promise<null> {
  return call(Command.SetPush, { push, source, held });
}
