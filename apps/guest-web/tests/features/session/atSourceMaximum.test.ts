import { atSourceMaximum } from '$src/features/session/atSourceMaximum';
import { FakeStream } from '$tests/support/fakes';

test('camera and microphone are asked for the most they report', async () => {
  const stream = new FakeStream();
  await atSourceMaximum(stream as unknown as MediaStream);
  const [audio, video] = stream.tracks;
  expect(video?.applied).toEqual({
    width: { ideal: 3840 },
    height: { ideal: 2160 },
    frameRate: { ideal: 60 },
  });
  expect(audio?.applied).toMatchObject({
    sampleRate: { ideal: 96000 },
    channelCount: { ideal: 2 },
    noiseSuppression: false,
    autoGainControl: false,
    echoCancellation: true,
  });
});
