const FIRST_COPY = 2;

/** `base`, or `base (n)` with the first `n` from 2 that no name in `taken` has. */
export function uniqueName(base: string, taken: readonly string[]): string {
  let name = base;
  for (let n = FIRST_COPY; taken.includes(name); n++) name = `${base} (${n})`;
  return name;
}
