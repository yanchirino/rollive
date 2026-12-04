import { follow } from '$src/features/mixer/meterBallistics';

test('peaks decay at the chosen rate and holds last 20 s, input peaks 1 s', () => {
  const DECAY = 20;
  let held = follow(undefined, -6, -3, 0, DECAY, 0);
  expect(held.channel).toEqual({ peak: -6, peakHold: -6, inputPeakHold: -3 });
  held = follow(held, -40, -40, 500, DECAY, 500);
  expect(held.channel.peak).toBeCloseTo(-16);
  expect(held.channel.peakHold).toBe(-6);
  expect(held.channel.inputPeakHold).toBe(-3);
  held = follow(held, -40, -40, 1_200, DECAY, 150);
  expect(held.channel.inputPeakHold).toBe(-40);
  held = follow(held, -50, -50, 20_001, DECAY, 18_801);
  expect(held.channel.peak).toBe(-50);
  expect(held.channel.peakHold).toBe(-50);
  held = follow(held, -1, -1, 20_100, DECAY, 99);
  expect(held.channel.peak).toBe(-1);
  expect(held.channel.peakHold).toBe(-1);
});
