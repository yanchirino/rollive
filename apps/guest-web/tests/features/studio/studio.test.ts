import { screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { devices } from '$src/features/devices/devices.svelte';
import { TOAST_MS } from '$src/features/studio/TOAST_MS';
import { FakeStream, FakeTrack, frames, sound, tones } from '$tests/support/fakes';
import { enterStudio } from '$tests/support/flow';
import { resetPage } from '$tests/support/reset';

beforeEach(resetPage);

test('your tile minimizes to a pill, expands and grows', async () => {
  await enterStudio('Marta');
  await userEvent.click(await screen.findByRole('button', { name: 'Minimize' }));
  expect(screen.getByText('Marta')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Expand' }));
  const grow = screen.getByRole('button', { name: 'Expand' });
  await userEvent.click(grow);
  expect(grow).toHaveAttribute('aria-pressed', 'true');
  await userEvent.click(grow);
  expect(grow).toHaveAttribute('aria-pressed', 'false');
});

test('your tile drags around the stage without leaving it, buttons aside', async () => {
  await enterStudio('Marta');
  const button = await screen.findByRole('button', { name: 'Minimize' });
  const tile = button.closest<HTMLElement>('.card');
  const stage = tile?.parentElement;
  if (!tile || !stage) throw new Error('no tile');
  Object.defineProperty(tile, 'offsetParent', { value: stage });
  tile.setPointerCapture = () => undefined;
  tile.getBoundingClientRect = () => new DOMRect(700, 400, 288, 162);
  stage.getBoundingClientRect = () => new DOMRect(0, 0, 1000, 600);
  const pointer = (target: Element, type: string, x: number, y: number) =>
    target.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: x, clientY: y }));
  pointer(button, 'pointerdown', 800, 450);
  pointer(tile, 'pointermove', 700, 400);
  await tick();
  expect(tile.style.translate).toBe('0px');
  pointer(tile, 'pointerdown', 800, 450);
  pointer(tile, 'pointermove', 700, 300);
  await tick();
  expect(tile.style.translate).toBe('-100px -150px');
  pointer(tile, 'pointermove', -5000, 5000);
  await tick();
  expect(tile.style.translate).toBe('-700px 38px');
  pointer(tile, 'pointerup', 0, 0);
  pointer(tile, 'pointermove', 800, 450);
  await tick();
  expect(tile.style.translate).toBe('-700px 38px');
});

test('a program picture that stops arriving shows as disconnected until frames return', async () => {
  const { peer } = await enterStudio();
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'performance'] });
  peer.feed(new FakeStream([new FakeTrack('audio'), new FakeTrack('video')]));
  await tick();
  expect(screen.getByText('Program')).toBeInTheDocument();
  frames.deliver();
  vi.advanceTimersByTime(1500);
  await tick();
  expect(screen.queryByText('Video disconnected')).toBeNull();
  vi.advanceTimersByTime(1500);
  await tick();
  expect(screen.getByText('Video disconnected')).toBeInTheDocument();
  frames.deliver();
  await tick();
  expect(screen.queryByText('Video disconnected')).toBeNull();
});

test('without a program picture the stage shows its sound and hides a camera that is off', async () => {
  const { peer } = await enterStudio();
  peer.feed(new FakeStream([new FakeTrack('audio')]));
  await vi.waitFor(() => expect(document.querySelector('canvas')).not.toBeNull());
  expect(screen.getByRole('button', { name: 'Minimize' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Turn off camera' }));
  expect(screen.queryByRole('button', { name: 'Minimize' })).toBeNull();
});

test('broadcast and recording show as badges and announce when they start', async () => {
  const { socket } = await enterStudio();
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
  socket.receive({ type: 'onAir', live: false, recording: true });
  await tick();
  expect(screen.getByText('Recording')).toBeInTheDocument();
  expect(screen.getByText('The host started recording')).toBeInTheDocument();
  socket.receive({ type: 'onAir', live: true, recording: true });
  await tick();
  expect(screen.getByText('Live')).toBeInTheDocument();
  expect(screen.getByText('The host went live')).toBeInTheDocument();
  vi.advanceTimersByTime(TOAST_MS);
  await tick();
  expect(screen.queryByText('The host went live')).toBeNull();
});

test('talking with the mic off brings up the hint', async () => {
  await enterStudio();
  await userEvent.click(screen.getByRole('button', { name: 'Turn off microphone' }));
  expect(devices.micOn).toBe(false);
  sound.level = 0.5;
  expect(
    await screen.findByText('Are you talking? Your mic is off', {}, { timeout: 3000 }),
  ).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Turn on microphone' }));
  expect(screen.queryByText('Are you talking? Your mic is off')).toBeNull();
});

test('device menus pick devices and test the speaker', async () => {
  await enterStudio();
  await userEvent.click(screen.getByRole('button', { name: 'Audio options' }));
  const menu = screen.getByRole('menu', { name: 'Audio options' });
  await userEvent.click(within(menu).getByRole('menuitemradio', { name: 'Microphone 2' }));
  expect(devices.micId).toBe('mic-2');
  await userEvent.click(within(menu).getByRole('menuitem', { name: 'Test audio' }));
  expect(tones).toHaveLength(1);
  await userEvent.click(document.body);
  expect(screen.queryByRole('menu')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Camera options' }));
  await userEvent.click(screen.getByRole('menuitemradio', { name: 'Studio Display' }));
  expect(devices.cameraId).toBe('cam-2');
});

test('more options go full screen, picture in picture and settings', async () => {
  const { peer } = await enterStudio();
  const requestFullscreen = vi.fn(() => Promise.resolve());
  document.documentElement.requestFullscreen = requestFullscreen;
  Object.defineProperty(document, 'pictureInPictureEnabled', { configurable: true, value: true });
  const pip = vi.fn(() => Promise.resolve());
  HTMLVideoElement.prototype.requestPictureInPicture = pip as never;
  peer.feed(new FakeStream());
  const more = screen.getByRole('button', { name: 'More options' });
  await userEvent.click(more);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Full screen' }));
  expect(requestFullscreen).toHaveBeenCalled();
  await userEvent.click(more);
  await userEvent.click(await screen.findByRole('menuitem', { name: 'Picture in picture' }));
  expect(pip).toHaveBeenCalled();
  await userEvent.click(more);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Settings' }));
  const dialog = screen.getByRole('dialog', { name: 'Settings' });
  expect(within(dialog).getByRole('meter')).toBeInTheDocument();
  await userEvent.click(within(dialog).getByRole('tab', { name: 'Video' }));
  expect(within(dialog).getByRole('combobox', { name: 'Camera' })).toBeInTheDocument();
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('settings test the speaker where the browser allows choosing it', async () => {
  Object.defineProperty(HTMLMediaElement.prototype, 'setSinkId', {
    configurable: true,
    value: () => Promise.resolve(),
  });
  await enterStudio();
  await userEvent.click(screen.getByRole('button', { name: 'More options' }));
  await userEvent.click(screen.getByRole('menuitem', { name: 'Settings' }));
  const dialog = screen.getByRole('dialog', { name: 'Settings' });
  await userEvent.click(within(dialog).getByRole('button', { name: 'Test' }));
  expect(tones).toHaveLength(1);
  await userEvent.click(within(dialog).getByRole('button', { name: 'Done' }));
  expect(screen.queryByRole('dialog')).toBeNull();
  Reflect.deleteProperty(HTMLMediaElement.prototype, 'setSinkId');
});

test('the waiting room tests the speaker', async () => {
  const { joinAs } = await import('$tests/support/flow');
  const socket = await joinAs('Leo');
  socket.receive({ type: 'waiting' });
  await userEvent.click(await screen.findByRole('button', { name: 'Test audio' }));
  expect(tones).toHaveLength(1);
});
