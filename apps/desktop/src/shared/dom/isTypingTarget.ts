/** Whether keys sent to `target` type text, so shortcuts must leave them alone. */
export function isTypingTarget(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement;
}
