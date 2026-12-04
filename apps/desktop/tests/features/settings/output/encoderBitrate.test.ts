import { bitrateOf, recordingEncoder } from '$src/features/settings/output/encoderBitrate';
import { encoder, setup } from '$tests/support/fixtures';

test('every encoder but ProRes has a bitrate', () => {
  expect(bitrateOf(encoder)).toBe(6000);
  const prores = { family: 'proRes' as const, variant: 'hq' as const };
  expect(bitrateOf(prores)).toBe(0);
});

test('recordings use the streaming encoder unless they have their own', () => {
  const own = setup('A');
  expect(bitrateOf(recordingEncoder(own))).toBe(12000);
  const shared = { ...own, recording: { ...own.recording, quality: 'sameAsStream' as const } };
  expect(recordingEncoder(shared)).toBe(own.stream.encoder);
});
