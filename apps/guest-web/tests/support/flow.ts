import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import { FakePeer, FakeSocket } from './fakes';

/** Renders the page and joins as `name`, leaving the socket open but unanswered. */
export async function joinAs(name: string): Promise<FakeSocket> {
  render(App);
  const field = await screen.findByLabelText('Your name');
  await userEvent.clear(field);
  await userEvent.type(field, name);
  await userEvent.click(screen.getByRole('button', { name: 'Join' }));
  const socket = FakeSocket.last as FakeSocket;
  socket.open();
  return socket;
}

/** Joins and gets admitted, returning the socket and the negotiated peer. */
export async function enterStudio(name = 'Marta'): Promise<{ socket: FakeSocket; peer: FakePeer }> {
  const socket = await joinAs(name);
  socket.receive({ type: 'admitted' });
  await vi.waitFor(() => expect(socket.sent[1]).toMatchObject({ type: 'offer' }));
  return { socket, peer: FakePeer.last as FakePeer };
}
