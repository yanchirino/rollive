import { dbToFader, faderToDb, FADER_MIN_DB } from '$src/features/mixer/faderScale';

test('the fader curve gives the upper range most of its travel and round-trips', () => {
  expect(faderToDb(1)).toBe(0);
  expect(faderToDb(0)).toBe(FADER_MIN_DB);
  expect(faderToDb(0.5)).toBeCloseTo(6 - 102 / Math.sqrt(17), 3);
  expect(faderToDb(0.75)).toBeGreaterThan(-10);
  for (const db of [-60, -30, -12.5, -3, -0.1]) expect(faderToDb(dbToFader(db))).toBeCloseTo(db, 4);
  expect(dbToFader(3)).toBe(1);
  expect(dbToFader(-200)).toBe(0);
});
