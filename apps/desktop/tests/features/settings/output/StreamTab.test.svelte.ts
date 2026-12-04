import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import StreamTab from '$src/features/settings/output/StreamTab.svelte';
import { setup } from '$tests/support/fixtures';
import { typeInto } from '$tests/support/typeInto';

test('reconnect, delay and the Twitch VOD track are edited within their ranges', async () => {
  const props = $state({ stream: setup('A').stream });
  render(StreamTab, { props });
  await userEvent.click(screen.getByRole('switch', { name: 'Reconectar automáticamente' }));
  await typeInto('Espera entre intentos', '90');
  await typeInto('Intentos máximos', '0');
  await userEvent.click(screen.getByRole('switch', { name: 'Bitrate dinámico' }));
  await userEvent.click(screen.getByRole('switch', { name: 'Retardo de emisión' }));
  await typeInto('Duración del retardo', '45');
  await userEvent.click(
    screen.getByRole('switch', { name: 'Conservar punto de corte al reconectar' }),
  );
  await typeInto('Umbral de descarte B', '800');
  expect(screen.queryByLabelText('Pista para el VOD')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('switch', { name: 'Pista VOD para Twitch' }));
  await userEvent.selectOptions(screen.getByLabelText('Pista para el VOD'), '4');
  expect(props.stream).toMatchObject({
    dropThresholdMs: 800,
    dynamicBitrate: true,
    reconnect: { enabled: false, retryDelayS: 30, maxRetries: 1 },
    delay: { enabled: true, seconds: 45, preserve: false },
    vod: { enabled: true, track: 4 },
  });
});
