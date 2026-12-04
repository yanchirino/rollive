import { encoderIdOf } from '$src/features/settings/output/encoder/encoderIdOf';
import { isStreamable } from '$src/features/settings/output/encoder/isStreamable';
import { encoder, hardwareEncoder } from '$tests/support/fixtures';

test('each settings value maps to the encoder it belongs to', () => {
  expect(encoderIdOf(encoder)).toBe('x264');
  expect(encoderIdOf({ family: 'proRes', variant: 'hq' })).toBe('proRes');
  expect(encoderIdOf({ family: 'vaapi', ...hardwareEncoder, codec: 'hevc' })).toBe('vaapiHevc');
  expect(encoderIdOf({ family: 'nvenc', preset: 'p5', ...hardwareEncoder })).toBe('nvencH264');
});

test('only ProRes is kept off streaming', () => {
  expect(isStreamable('proRes')).toBe(false);
  expect(isStreamable('videoToolboxHevc')).toBe(true);
});
