import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import CustomDestinationEditor from '$src/features/settings/accounts/CustomDestinationEditor.svelte';
import { destination } from '$tests/support/fixtures';

const blank = destination({ id: 'c1', platform: 'custom', name: '' });

function open(initial = blank) {
  const onsave = vi.fn();
  const oncancel = vi.fn();
  render(CustomDestinationEditor, { destination: initial, onsave, oncancel });
  return { onsave, oncancel };
}

test('srt asks for its own fields and validates the passphrase length', async () => {
  const { onsave } = open();
  await userEvent.selectOptions(screen.getByLabelText('Protocolo'), 'srt');
  const server = screen.getByLabelText('URL del servidor');
  expect(server).toHaveValue('srt://');
  expect(screen.getByLabelText('Modo')).toBeDisabled();
  await userEvent.type(screen.getByLabelText('Nombre'), 'Estudio remoto');
  await userEvent.type(server, '203.0.113.10:9000');
  await userEvent.type(screen.getByLabelText('ID de flujo'), 'estudio/remoto');
  const latency = screen.getByLabelText('Latencia');
  await userEvent.clear(latency);
  await userEvent.type(latency, '200');
  await userEvent.tab();
  const passphrase = screen.getByLabelText('Frase de paso');
  await userEvent.type(passphrase, 'corta');
  const save = screen.getByRole('button', { name: 'Guardar' });
  expect(save).toBeDisabled();
  expect(passphrase).toHaveAttribute('aria-invalid', 'true');
  await userEvent.type(passphrase, '-pero-valida');
  await userEvent.click(save);
  expect(onsave).toHaveBeenCalledWith(
    expect.objectContaining({
      name: 'Estudio remoto',
      server: 'srt://203.0.113.10:9000',
      protocol: 'srt',
      srt: { streamId: 'estudio/remoto', latencyMs: 200 },
    }),
    'corta-pero-valida',
  );
});

test('whip takes an endpoint and a bearer token', async () => {
  const { onsave } = open();
  await userEvent.selectOptions(screen.getByLabelText('Protocolo'), 'whip');
  await userEvent.type(screen.getByLabelText('Nombre'), 'Servidor WHIP');
  const endpoint = screen.getByLabelText('Endpoint');
  await userEvent.clear(endpoint);
  await userEvent.type(endpoint, 'srt://nope');
  expect(endpoint).toHaveAttribute('aria-invalid', 'true');
  expect(screen.getByRole('button', { name: 'Guardar' })).toBeDisabled();
  await userEvent.clear(endpoint);
  await userEvent.type(endpoint, 'https://whip.miservidor.com/live');
  const token = screen.getByLabelText('Token bearer');
  await userEvent.type(token, 'tok');
  expect(token).toHaveAttribute('type', 'password');
  await userEvent.click(screen.getByRole('button', { name: 'Mostrar' }));
  expect(token).toHaveAttribute('type', 'text');
  await userEvent.click(screen.getByRole('button', { name: 'Ocultar' }));
  expect(token).toHaveAttribute('type', 'password');
  expect(screen.queryByLabelText('ID de flujo')).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Guardar' }));
  expect(onsave).toHaveBeenCalledWith(
    expect.objectContaining({ protocol: 'whip', server: 'https://whip.miservidor.com/live' }),
    'tok',
  );
});

test('rtmps destinations reopen as rtmps and switching keeps the address', async () => {
  const { onsave, oncancel } = open(
    destination({
      id: 'c2',
      platform: 'custom',
      name: 'Propio',
      server: 'rtmps://live.miservidor.com/app',
    }),
  );
  const protocol = screen.getByLabelText('Protocolo');
  expect(protocol).toHaveValue('rtmps');
  expect(screen.getByLabelText('Clave de emisión')).toBeInTheDocument();
  await userEvent.selectOptions(protocol, 'rtmp');
  expect(screen.getByLabelText('Servidor')).toHaveValue('rtmp://live.miservidor.com/app');
  await userEvent.click(screen.getByRole('button', { name: 'Guardar' }));
  expect(onsave).toHaveBeenCalledWith(
    expect.objectContaining({ protocol: 'rtmp', server: 'rtmp://live.miservidor.com/app' }),
    '',
  );
  await userEvent.click(screen.getByRole('button', { name: 'Cancelar' }));
  expect(oncancel).toHaveBeenCalled();
});
