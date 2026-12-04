import { render, screen } from '@testing-library/svelte';
import AddSourceDialog from '$src/features/sources/add/AddSourceDialog.svelte';
import { Command } from '$src/shared/ipc/Command';
import { at } from '$tests/support/at';
import { fakeBackend } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

test('the browser type is not offered when this build has no browser engine', async () => {
  fakeBackend({ [Command.BrowserAvailable]: () => false });
  const current = richSetup();
  const target = at(current.scenes.scenes, 0);
  render(AddSourceDialog, { props: { collection: current.scenes, target, onclose: vi.fn() } });
  expect(await screen.findByRole('button', { name: /Invitado remoto/ })).toBeInTheDocument();
  await vi.waitFor(() =>
    expect(screen.queryByRole('button', { name: /Navegador/ })).not.toBeInTheDocument(),
  );
});
