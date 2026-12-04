let context: AudioContext | null = null;

/** One context for the whole page; browsers only start it after a user gesture. */
export function audioContext(): AudioContext {
  context ??= new AudioContext();
  if (context.state === 'suspended') void context.resume();
  return context;
}
