import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '$src/App.svelte';
import { DeviceKind } from '$src/features/devices/DeviceKind';
import { SPEECH } from '$src/features/devices/SPEECH';
import { analyserFor } from '$src/features/devices/analyserFor';
import { deviceName } from '$src/features/devices/deviceName';
import {
  acquire,
  choose,
  devices,
  hasCamera,
  toggleCam,
  toggleMic,
} from '$src/features/devices/devices.svelte';
import { levelOf } from '$src/features/devices/levelOf';
import { playTestTone } from '$src/features/devices/playTestTone';
import { prefs } from '$src/features/devices/prefs';
import { speechWatch } from '$src/features/devices/speechWatch';
import { FakeStream, FakeTrack, sound, tones } from '$tests/support/fakes';
import { enterStudio } from '$tests/support/flow';
import { resetPage } from '$tests/support/reset';

beforeEach(resetPage);

test('prefs survive garbage and keep what was saved', () => {
  expect(prefs.read()).toEqual({ name: '', micId: '', cameraId: '', speakerId: '' });
  prefs.save({ name: 'Ana' });
  prefs.save({ micId: 'mic-2' });
  expect(prefs.read()).toMatchObject({ name: 'Ana', micId: 'mic-2' });
  localStorage.setItem('rollive.guest.prefs', '{oops');
  expect(prefs.read().name).toBe('');
});

test('acquiring lists devices and names the unlabelled ones', async () => {
  await acquire(false);
  expect(devices.mics.map((d) => d.deviceId)).toEqual(['mic-1', 'mic-2']);
  expect(devices.speakers).toHaveLength(1);
  expect(devices.cameras).toHaveLength(2);
  expect(hasCamera()).toBe(true);
  const [first, second] = devices.mics as [MediaDeviceInfo, MediaDeviceInfo];
  expect(deviceName(first, DeviceKind.Mic, 0)).toBe('MacBook Pro Microphone');
  expect(deviceName(second, DeviceKind.Mic, 1)).toBe('Microphone 2');
  await acquire(true);
  expect(hasCamera()).toBe(false);
});

test('remembered devices are asked for and toggles mute the tracks', async () => {
  devices.micId = 'mic-2';
  await acquire(false);
  expect(navigator.mediaDevices.getUserMedia).toHaveBeenLastCalledWith({
    audio: { deviceId: { ideal: 'mic-2' } },
    video: true,
  });
  toggleMic();
  toggleCam();
  const local = devices.local as unknown as FakeStream;
  expect(local.getTracks().every((t) => !t.enabled)).toBe(true);
  toggleMic();
  expect(local.getAudioTracks()[0]?.enabled).toBe(true);
});

test('changing devices swaps the sent track without renegotiating', async () => {
  const { peer, socket } = await enterStudio();
  const offers = socket.sent.length;
  await choose(DeviceKind.Mic, 'mic-2');
  await choose(DeviceKind.Camera, 'cam-2');
  await choose(DeviceKind.Speaker, 'spk-1');
  expect(peer.senders.map((s) => s.track.kind)).toEqual(['audio', 'video']);
  const local = devices.local as unknown as FakeStream;
  expect(peer.senders[0]?.track).toBe(local.getAudioTracks()[0]);
  expect(peer.senders[1]?.track).toBe(local.getVideoTracks()[0]);
  expect(prefs.read()).toMatchObject({ micId: 'mic-2', cameraId: 'cam-2', speakerId: 'spk-1' });
  expect(socket.sent).toHaveLength(offers);
});

test('a device change before any media is a no-op', async () => {
  await choose(DeviceKind.Camera, 'cam-2');
  expect(devices.local).toBeNull();
  expect(devices.cameraId).toBe('cam-2');
});

test('the join page offers every device and toggles from its preview', async () => {
  Object.defineProperty(HTMLMediaElement.prototype, 'setSinkId', {
    configurable: true,
    value: () => Promise.resolve(),
  });
  render(App);
  const mic = await screen.findByRole('combobox', { name: 'Microphone' });
  expect(screen.getByRole('combobox', { name: 'Speaker' })).toBeInTheDocument();
  await userEvent.selectOptions(await screen.findByRole('combobox', { name: 'Camera' }), 'cam-2');
  expect(devices.cameraId).toBe('cam-2');
  await userEvent.selectOptions(mic, 'mic-2');
  expect(devices.micId).toBe('mic-2');
  await userEvent.click(screen.getByRole('button', { name: 'Turn off microphone' }));
  await userEvent.click(screen.getByRole('button', { name: 'Turn off camera' }));
  expect(screen.getByRole('button', { name: 'Turn on microphone' })).toHaveClass('off');
  expect(screen.queryByLabelText('Your name', { selector: 'video' })).toBeNull();
  Reflect.deleteProperty(HTMLMediaElement.prototype, 'setSinkId');
});

test('levels and the test tone run on the shared audio context', async () => {
  sound.level = 0.5;
  const { analyser, close } = analyserFor(new FakeStream() as unknown as MediaStream);
  expect(levelOf(analyser)).toBeCloseTo(0.5);
  close();
  await playTestTone('spk-1');
  expect(tones[0]?.started).toBe(true);
});

test('speech shows the hint after holding and hides after quiet, with a cooldown', () => {
  const watch = speechWatch();
  const FRAME_MS = 50;
  /** Feeds one level for a span of time, as animation frames would, returning the last answer. */
  const hold = (level: number, from: number, to: number) => {
    let shown = false;
    for (let now = from; now <= to; now += FRAME_MS) shown = watch(level, now);
    return shown;
  };
  expect(hold(SPEECH.level, 0, SPEECH.holdMs - FRAME_MS)).toBe(false);
  expect(hold(SPEECH.level, SPEECH.holdMs, SPEECH.holdMs)).toBe(true);
  const quietEnd = SPEECH.holdMs + SPEECH.quietMs;
  expect(hold(0, SPEECH.holdMs + FRAME_MS, quietEnd - FRAME_MS)).toBe(true);
  expect(hold(0, quietEnd, quietEnd)).toBe(false);
  expect(hold(SPEECH.level, quietEnd + FRAME_MS, quietEnd + 2 * SPEECH.holdMs)).toBe(false);
  const later = quietEnd + SPEECH.cooldownMs + SPEECH.holdMs;
  expect(hold(SPEECH.level, quietEnd + 2 * SPEECH.holdMs + FRAME_MS, later)).toBe(true);
});

test('fake tracks clone as their own kind', () => {
  expect(new FakeTrack('audio').clone().kind).toBe('audio');
});
