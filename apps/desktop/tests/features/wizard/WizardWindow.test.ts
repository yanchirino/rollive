import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import WizardWindow from '$src/features/wizard/WizardWindow.svelte';
import type { Recommendation } from '$src/shared/bindings/Recommendation';
import { setups } from '$src/features/setups/setupStore.svelte';
import { prefs } from '$src/features/settings/prefs/prefsStore.svelte';
import { Command } from '$src/shared/ipc/Command';
import { argsOf, DEFAULT_PREFS, fakeBackend } from '$tests/support/backend';
import { destination, setup } from '$tests/support/fixtures';

const twitch = destination({ id: 't', platform: 'twitch', name: 'Twitch' });
const recommendation: Recommendation = {
  outputWidth: 1280,
  outputHeight: 720,
  fps: 30,
  streamKbps: 3750,
  recordKbps: 6000,
  hardwareEncoder: true,
  probes: [
    { id: 't', latencyMs: 38, uploadKbps: 5000 },
    { id: 'gone', latencyMs: null, uploadKbps: 1 },
  ],
};

test('walks usage, video and test steps and applies the result', async () => {
  const applied = { ...setup('A'), destinations: [twitch.id] };
  prefs.value = { ...DEFAULT_PREFS, destinations: [twitch] };
  const { calls } = fakeBackend({
    [Command.RunWizard]: () => recommendation,
    [Command.ApplyRecommendation]: () => applied,
  });
  const onclose = vi.fn();
  render(WizardWindow, { setup: { ...setup('A'), destinations: [twitch.id] }, onclose });
  expect(screen.getByRole('radio', { name: 'Emitir y grabar' })).toHaveAttribute(
    'aria-checked',
    'true',
  );
  await userEvent.click(screen.getByRole('radio', { name: 'Emitir' }));
  await userEvent.click(screen.getByRole('button', { name: 'Siguiente' }));
  await userEvent.click(screen.getByRole('button', { name: 'Atrás' }));
  await userEvent.click(screen.getByRole('button', { name: 'Siguiente' }));
  await userEvent.click(screen.getByRole('radio', { name: '1440p' }));
  await userEvent.click(screen.getByRole('radio', { name: '30 fps' }));
  await userEvent.click(screen.getByRole('button', { name: 'Probar' }));
  expect(await screen.findByText('1280×720')).toBeInTheDocument();
  expect(argsOf(calls, Command.RunWizard)[0]).toEqual({
    request: { usage: 'stream', maxHeight: 1440, fps: 30 },
  });
  expect(screen.getByText('3750 kbps')).toBeInTheDocument();
  expect(screen.queryByText('Bitrate de grabación')).not.toBeInTheDocument();
  const network = screen.getByRole('region', { name: 'Prueba de red' });
  expect(within(network).getByText('38 ms')).toBeInTheDocument();
  expect(within(network).queryByText('1 kbps')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Atrás' }));
  expect(screen.getByRole('radio', { name: '1440p' })).toHaveAttribute('aria-checked', 'true');
  await userEvent.click(screen.getByRole('button', { name: 'Probar' }));
  await userEvent.click(await screen.findByRole('button', { name: 'Aplicar ajustes' }));
  expect(setups.active).toEqual(applied);
  expect(onclose).toHaveBeenCalled();
});

test('a failed test can be retried; record-only shows recording bitrate', async () => {
  let attempts = 0;
  fakeBackend({
    [Command.RunWizard]: () => {
      attempts += 1;
      if (attempts === 1) throw new Error('offline');
      return { ...recommendation, hardwareEncoder: false, probes: [] };
    },
  });
  render(WizardWindow, { setup: setup('A', 'record'), onclose: vi.fn() });
  expect(screen.getByRole('radio', { name: 'Grabar' })).toHaveAttribute('aria-checked', 'true');
  await userEvent.click(screen.getByRole('button', { name: 'Siguiente' }));
  await userEvent.click(screen.getByRole('button', { name: 'Probar' }));
  expect(await screen.findByText('La prueba falló')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Probar' }));
  expect(await screen.findByText('x264 (CPU)')).toBeInTheDocument();
  expect(screen.getByText('6000 kbps')).toBeInTheDocument();
  expect(screen.queryByText('Bitrate de emisión')).not.toBeInTheDocument();
  expect(screen.queryByRole('region', { name: 'Prueba de red' })).not.toBeInTheDocument();
});
