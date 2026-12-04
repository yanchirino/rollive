const SEPARATORS = /[\\/]/;

/** The last segment of a path, whichever separator the system uses. */
export function basename(path: string): string {
  return path.split(SEPARATORS).filter(Boolean).pop() ?? path;
}
