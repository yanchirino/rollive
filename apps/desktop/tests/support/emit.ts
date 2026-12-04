type RunCallback = (id: number, data: { event: string; payload: unknown }) => void;

/** Delivers a backend event to the listener registered with `handler`. */
export function emitEvent(handler: number, event: string, payload: unknown): void {
  const internals = Reflect.get(window, '__TAURI_INTERNALS__') as { runCallback: RunCallback };
  internals.runCallback(handler, { event, payload });
}
