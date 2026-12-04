import { clampRange } from '$src/features/recordings/clampRange';

const today = '2026-12-03';

test('open bounds and a valid range pass through', () => {
  expect(clampRange({ from: '', to: '' }, 'from', today)).toEqual({ from: '', to: '' });
  expect(clampRange({ from: '2026-11-01', to: '2026-11-30' }, 'to', today)).toEqual({
    from: '2026-11-01',
    to: '2026-11-30',
  });
});

test('future days are capped at today', () => {
  expect(clampRange({ from: '2027-01-01', to: '' }, 'from', today)).toEqual({
    from: today,
    to: '',
  });
  expect(clampRange({ from: '', to: '275760-01-01' }, 'to', today)).toEqual({
    from: '',
    to: today,
  });
});

test('crossed bounds follow the one just edited', () => {
  const crossed = { from: '2026-11-20', to: '2026-11-10' };
  expect(clampRange(crossed, 'from', today)).toEqual({ from: '2026-11-20', to: '2026-11-20' });
  expect(clampRange(crossed, 'to', today)).toEqual({ from: '2026-11-10', to: '2026-11-10' });
});
