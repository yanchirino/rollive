import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import ReplayButton from '$src/features/replay/ReplayButton.svelte';
import { replay } from '$src/features/replay/replayStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, fakeBackend } from '$tests/support/backend';

test('saves the replay from the header and confirms briefly', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { calls } = fakeBackend({ [Command.SaveReplay]: () => '/m/Repetición.mp4' });
  render(ReplayButton, { seconds: 30 });
  await userEvent.click(screen.getByRole('button', { name: /Guardar repetición/ }));
  expect(await screen.findByText('Guardada')).toBeInTheDocument();
  vi.advanceTimersByTime(2000);
  expect(replay.saved).toBe(false);
  expect(argsOf(calls, Command.SaveReplay)).toHaveLength(1);
  vi.useRealTimers();
});
