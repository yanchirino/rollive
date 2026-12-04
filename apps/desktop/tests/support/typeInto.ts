import { screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';

/** Replaces the text of the field labelled `label` and commits it. */
export async function typeInto(label: string, text: string): Promise<void> {
  const field = screen.getByLabelText(label);
  await userEvent.clear(field);
  await userEvent.type(field, text);
  field.blur();
}
