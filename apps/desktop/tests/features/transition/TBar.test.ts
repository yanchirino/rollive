import { fireEvent, render, screen } from '@testing-library/svelte';
import TBar from '$src/features/transition/TBar.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf } from '$tests/support/backend';
import { transitionBackend } from '$tests/features/transition/transitionBackend';

async function drag(bar: HTMLElement, value: number) {
  await fireEvent.input(bar, { target: { value: String(value) } });
}

test('drags the transition and holds it where it is let go mid-way', async () => {
  const { calls } = transitionBackend();
  render(TBar, { cued: true });
  const bar = screen.getByRole('slider', { name: 'Transición manual' });
  await drag(bar, 300);
  await drag(bar, 512);
  await fireEvent.change(bar);
  expect(argsOf(calls, Command.MoveTbar)).toEqual([{ position: 300 }, { position: 512 }]);
  expect(argsOf(calls, Command.ReleaseTbar)).toEqual([{ position: 512 }]);
  expect(bar).toHaveValue('512');
  expect(bar).toHaveAttribute('aria-valuetext', '50 %');
});

test('returns to the start when let go near either end', async () => {
  const { calls } = transitionBackend();
  render(TBar, { cued: true });
  const bar = screen.getByRole('slider', { name: 'Transición manual' });
  await drag(bar, 1000);
  await fireEvent.change(bar);
  expect(argsOf(calls, Command.ReleaseTbar)).toEqual([{ position: 1000 }]);
  expect(bar).toHaveValue('0');
});

test('is disabled with nothing cued', () => {
  transitionBackend();
  render(TBar, { cued: false });
  expect(screen.getByRole('slider', { name: 'Transición manual' })).toBeDisabled();
});
