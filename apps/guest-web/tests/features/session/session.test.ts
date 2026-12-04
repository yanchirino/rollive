import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import { AUDIO_MAX_BITRATE } from '$src/features/session/AUDIO_MAX_BITRATE';
import { GATHER_LIMIT_MS } from '$src/features/session/GATHER_LIMIT_MS';
import { VIDEO_MAX_BITRATE } from '$src/features/session/VIDEO_MAX_BITRATE';
import { gathered } from '$src/features/session/gathered';
import { loadStudio } from '$src/features/session/loadStudio';
import { parseServerMessage } from '$src/features/session/parseServerMessage';
import { session } from '$src/features/session/session.svelte';
import { signalingUrl } from '$src/features/session/signalingUrl';
import { dictionaryFor } from '$src/shared/i18n/translator';
import { FakeStream, installFakes } from '$tests/support/fakes';
import { enterStudio, joinAs } from '$tests/support/flow';
import { resetPage } from '$tests/support/reset';

beforeEach(resetPage);

test('helpers pick language, socket url and valid messages', () => {
  expect(dictionaryFor('es-ES')['join.enter']).toBe('Entrar');
  expect(dictionaryFor('fr')['join.enter']).toBe('Join');
  expect(signalingUrl({ protocol: 'https:', host: 'a.trycloudflare.com' })).toBe(
    'wss://a.trycloudflare.com/ws',
  );
  expect(signalingUrl({ protocol: 'http:', host: 'localhost:9' })).toBe('ws://localhost:9/ws');
  expect(parseServerMessage('{"type":"waiting"}')).toEqual({ type: 'waiting' });
  expect(parseServerMessage('{"type":"nope"}')).toBeNull();
  expect(parseServerMessage('42')).toBeNull();
  expect(parseServerMessage('{oops')).toBeNull();
});

test('gathering already complete resolves at once', async () => {
  const peer = { iceGatheringState: 'complete' } as RTCPeerConnection;
  await expect(gathered(peer)).resolves.toBeUndefined();
});

test('the studio name comes from the server and survives a broken answer', async () => {
  await expect(loadStudio()).resolves.toEqual({ name: 'Podcast' });
  vi.stubGlobal('fetch', () => Promise.resolve({ json: () => Promise.resolve({ name: 3 }) }));
  await expect(loadStudio()).resolves.toEqual({ name: '' });
  vi.stubGlobal('fetch', () => Promise.reject(new Error('offline')));
  await expect(loadStudio()).resolves.toEqual({ name: '' });
});

test('joins, waits, goes live with an offer and leaves', async () => {
  const socket = await joinAs(' Marta ');
  expect(socket.sent[0]).toMatchObject({ type: 'join', name: 'Marta', audioOnly: false });
  expect(screen.getAllByText('Podcast').length).toBeGreaterThan(0);
  socket.receive({ type: 'waiting' });
  expect(await screen.findByText('Hold on, the host will let you in soon')).toBeInTheDocument();
  socket.receive({ type: 'admitted' });
  await vi.waitFor(() => expect(socket.sent[1]).toEqual({ type: 'offer', sdp: 'v=0' }));
  const { FakePeer } = await import('$tests/support/fakes');
  const peer = FakePeer.last as InstanceType<typeof FakePeer>;
  expect(peer.added.map((init) => init.sendEncodings)).toEqual([
    [{ maxBitrate: AUDIO_MAX_BITRATE }],
    [{ maxBitrate: VIDEO_MAX_BITRATE }],
  ]);
  expect(peer.senders.map((s) => s.parameters.degradationPreference)).toEqual([
    undefined,
    'maintain-resolution',
  ]);
  socket.receive({ type: 'answer', sdp: 'answer' });
  await vi.waitFor(() => expect(peer.remote).toEqual({ type: 'answer', sdp: 'answer' }));
  peer.feed(new FakeStream());
  expect(await screen.findByLabelText('Program')).toBeInTheDocument();
  socket.receive('garbage');
  await userEvent.click(screen.getByRole('button', { name: 'Leave the studio' }));
  expect(screen.getByText('You left the studio')).toBeInTheDocument();
  expect(peer.closed && socket.closed).toBe(true);
  await userEvent.click(screen.getByRole('button', { name: 'Join again' }));
  expect(await screen.findByRole('button', { name: 'Join' })).toBeInTheDocument();
});

test('leaving the waiting room ends the session', async () => {
  const socket = await joinAs('Leo');
  socket.receive({ type: 'waiting' });
  await userEvent.click(await screen.findByRole('button', { name: 'Leave' }));
  expect(screen.getByText('You left the studio')).toBeInTheDocument();
  expect(socket.closed).toBe(true);
});

test('refusals explain themselves and a full studio can be retried', async () => {
  render(App);
  await userEvent.click(await screen.findByRole('checkbox', { name: 'Audio only' }));
  await userEvent.type(screen.getByLabelText('Your name'), 'Eva');
  await userEvent.click(screen.getByRole('button', { name: 'Join' }));
  const { FakeSocket } = await import('$tests/support/fakes');
  const first = FakeSocket.last as InstanceType<typeof FakeSocket>;
  first.open();
  expect(first.sent[0]).toMatchObject({ audioOnly: true });
  first.receive({ type: 'refused', reason: 'audioOnlyNotAllowed' });
  expect(await screen.findByRole('alert')).toHaveTextContent('audio-only');
  await userEvent.click(screen.getByRole('button', { name: 'Join' }));
  const second = FakeSocket.last as InstanceType<typeof FakeSocket>;
  second.open();
  second.receive({ type: 'refused', reason: 'full' });
  expect(await screen.findByText('The studio is full')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByRole('button', { name: 'Join' })).toBeInTheDocument();
});

test('the host turning a guest away depends on where they were', async () => {
  const waiting = await joinAs('Leo');
  waiting.receive({ type: 'waiting' });
  await screen.findByRole('status');
  waiting.receive({ type: 'removed' });
  expect(await screen.findByText('The host did not let you in')).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: 'Join again' })).toBeNull();
});

test('removal from the studio says so', async () => {
  const { socket } = await enterStudio();
  socket.receive({ type: 'removed' });
  expect(await screen.findByText('The session has ended')).toBeInTheDocument();
  expect(session.remote).toBeNull();
});

test('missing camera or microphone can be retried', async () => {
  vi.stubGlobal('isSecureContext', true);
  installFakes(() => Promise.reject(new Error('denied')));
  render(App);
  expect(await screen.findByRole('alert')).toHaveTextContent('not available');
  expect(screen.getByText('Allow them from the lock in the address bar')).toBeInTheDocument();
  installFakes(() => Promise.resolve(new FakeStream()));
  await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByRole('button', { name: 'Join' })).toBeInTheDocument();
});

test('an insecure link says the camera needs https', async () => {
  vi.stubGlobal('isSecureContext', false);
  installFakes(() => Promise.reject(new Error('denied')));
  render(App);
  expect(await screen.findByRole('alert')).toHaveTextContent('https');
});

test('the offer leaves without waiting for candidates that never finish gathering', async () => {
  vi.useFakeTimers({ toFake: ['setTimeout'] });
  const stuck = Object.assign(new EventTarget(), { iceGatheringState: 'gathering' });
  let done = false;
  void gathered(stuck as RTCPeerConnection).then(() => (done = true));
  await vi.advanceTimersByTimeAsync(GATHER_LIMIT_MS - 1);
  expect(done).toBe(false);
  await vi.advanceTimersByTimeAsync(1);
  expect(done).toBe(true);
});
