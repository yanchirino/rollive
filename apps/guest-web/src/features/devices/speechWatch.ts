import { SPEECH } from './SPEECH';

/** Decides from a stream of levels whether to tell a muted guest they seem to be talking. */
export function speechWatch() {
  let loudSince: number | null = null;
  let lastLoud = 0;
  let shownAt: number | null = null;
  let hiddenAt = -Infinity;
  return (level: number, now: number): boolean => {
    if (level >= SPEECH.level) {
      if (loudSince === null || now - lastLoud >= SPEECH.holdMs) loudSince = now;
      lastLoud = now;
    } else if (now - lastLoud >= SPEECH.holdMs) {
      loudSince = null;
    }
    if (shownAt === null) {
      const held = loudSince !== null && now - loudSince >= SPEECH.holdMs;
      if (held && now - hiddenAt >= SPEECH.cooldownMs) shownAt = now;
    } else if (now - lastLoud >= SPEECH.quietMs) {
      shownAt = null;
      hiddenAt = now;
    }
    return shownAt !== null;
  };
}
