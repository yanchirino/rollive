import { render, screen } from '@testing-library/svelte';
import App from '$src/App.svelte';
import { RECONNECT_DELAYS_MS } from '$src/features/session/RECONNECT_DELAYS_MS';
import { guestToken } from '$src/features/session/guestToken';
import { lastJoin } from '$src/features/session/lastJoin';
import { leave, session } from '$src/features/session/session.svelte';
import { FakePeer, FakeSocket, FakeTrack } from '$tests/support/fakes';
import { enterStudio } from '$tests/support/flow';
import { resetPage } from '$tests/support/reset';

beforeEach(resetPage);

test('the browser keeps one token and the tab remembers how it joined', () => {
  const token = guestToken();
  expect(guestToken()).toBe(token);
  expect(lastJoin.read()).toBeNull();
  lastJoin.save({ name: 'Ana', audioOnly: true });
  expect(lastJoin.read()).toEqual({ name: 'Ana', audioOnly: true });
  sessionStorage.setItem('rollive.guest.join', '{"name":3}');
  expect(lastJoin.read()).toBeNull();
});

test('a dropped connection shows reconnecting and rejoins with the same token', async () => {
  const { socket: first } = await enterStudio('Ana');
  const token = (first.sent[0] as { token: string }).token;
  expect(token).toBe(guestToken());

  vi.useFakeTimers();
  first.drop();
  expect(await screen.findByText('Reconnecting…')).toBeInTheDocument();
  await vi.advanceTimersByTimeAsync(RECONNECT_DELAYS_MS[0]);
  const second = FakeSocket.last as FakeSocket;
  expect(second).not.toBe(first);
  second.open();
  expect(second.sent[0]).toMatchObject({ type: 'join', name: 'Ana', token });
  vi.useRealTimers();
  second.receive({ type: 'admitted' });
  expect(await screen.findByRole('button', { name: 'Leave the studio' })).toBeInTheDocument();

  leave();
  second.drop();
  expect(FakeSocket.last).toBe(second);
  expect(lastJoin.read()).toBeNull();
});

test('a reload enters again with what the tab joined with', async () => {
  lastJoin.save({ name: 'Leo', audioOnly: false });
  render(App);
  await vi.waitFor(() => expect(FakeSocket.last).not.toBeNull());
  const socket = FakeSocket.last as FakeSocket;
  socket.open();
  expect(socket.sent[0]).toMatchObject({ type: 'join', name: 'Leo', audioOnly: false });
});

test('studio tracks without a stream still show', async () => {
  await enterStudio('Eva');
  const event = new Event('track');
  Object.assign(event, { streams: [], track: new FakeTrack('video') });
  (FakePeer.last as FakePeer).dispatchEvent(event);
  expect(session.remote).not.toBeNull();
  expect(session.remoteVideo).toBe(true);
});
