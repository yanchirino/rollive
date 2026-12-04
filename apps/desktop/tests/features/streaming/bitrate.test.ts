import { bitrateKbps, droppedPercent } from '$src/features/streaming/bitrate';

test('bitrate is kbit per second between samples', () => {
  expect(bitrateKbps(0, 750_000, 1000)).toBe(6000);
  expect(bitrateKbps(100, 50, 1000)).toBe(0);
  expect(bitrateKbps(0, 10, 0)).toBe(0);
});

test('dropped percent is relative to everything queued', () => {
  expect(droppedPercent(1, 99)).toBe(1);
  expect(droppedPercent(0, 0)).toBe(0);
});
