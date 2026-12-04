interface Section<R> {
  key: string;
  rows: readonly R[];
}

/** `continued` marks the second half of a halved section. */
type Part<S> = S & { continued?: boolean };

/**
 * Splits sections into two columns of similar height, keeping each section whole; a lone
 * section is halved instead, so one long group never leaves the second column empty.
 */
export function balanceColumns<S extends Section<unknown>>(
  sections: readonly S[],
): [Part<S>[], Part<S>[]] {
  const [only] = sections;
  if (sections.length === 1 && only) {
    const half = Math.ceil(only.rows.length / 2);
    const right = only.rows.slice(half);
    return [
      [{ ...only, rows: only.rows.slice(0, half) }],
      right.length > 0 ? [{ ...only, key: `${only.key}:2`, rows: right, continued: true }] : [],
    ];
  }
  const columns: [Part<S>[], Part<S>[]] = [[], []];
  let left = 0;
  let right = 0;
  for (const section of sections) {
    const height = section.rows.length + 1;
    if (left <= right) {
      columns[0].push(section);
      left += height;
    } else {
      columns[1].push(section);
      right += height;
    }
  }
  return columns;
}
