import { acceptsServer, transportOf } from '$src/features/settings/accounts/transports';
import { destination } from '$tests/support/fixtures';

test('the transport follows the protocol and, for rtmp, the scheme', () => {
  const custom = destination({ id: 'x', platform: 'custom', name: 'X' });
  expect(transportOf(custom)).toBe('rtmp');
  expect(transportOf({ ...custom, server: ' RTMPS://host/app' })).toBe('rtmps');
  expect(transportOf({ ...custom, protocol: 'srt' })).toBe('srt');
  expect(transportOf({ ...custom, protocol: 'whip' })).toBe('whip');
});

test('servers must use a scheme of their protocol', () => {
  expect(acceptsServer('rtmp', 'rtmps://host/app')).toBe(true);
  expect(acceptsServer('rtmps', 'rtmp://host/app')).toBe(true);
  expect(acceptsServer('srt', 'srt://')).toBe(false);
  expect(acceptsServer('srt', 'srt://host:9000')).toBe(true);
  expect(acceptsServer('whip', 'http://127.0.0.1/whip')).toBe(true);
  expect(acceptsServer('whip', 'rtmp://host')).toBe(false);
});
