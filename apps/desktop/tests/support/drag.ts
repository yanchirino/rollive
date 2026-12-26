import { fireEvent } from '@testing-library/svelte';

const ROW_PX = 40;

/** Lays the rows out in a column, which jsdom does not do. */
function layOut(rows: HTMLElement[]) {
  for (const [i, row] of rows.entries()) {
    row.getBoundingClientRect = () => new DOMRect(0, i * ROW_PX, 200, ROW_PX);
    row.scrollIntoView = () => undefined;
  }
}

/** Presses the row at `from` and moves into the gap `slot`, without releasing. */
export async function dragOver(rows: HTMLElement[], from: number, slot: number) {
  layOut(rows);
  const row = rows[from];
  if (!row) throw new Error('row');
  await fireEvent.pointerDown(row, { button: 0, clientY: (from + 0.5) * ROW_PX });
  await fireEvent.pointerMove(window, { clientY: slot * ROW_PX });
}

export async function dragRow(rows: HTMLElement[], from: number, slot: number) {
  await dragOver(rows, from, slot);
  await fireEvent.pointerUp(window);
}
