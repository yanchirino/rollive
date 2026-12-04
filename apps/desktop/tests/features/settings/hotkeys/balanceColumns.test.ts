import { balanceColumns } from '$src/features/settings/hotkeys/balanceColumns';

const section = (key: string, size: number) => ({ key, rows: Array.from({ length: size }) });

test('whole sections go to the shorter column', () => {
  const [left, right] = balanceColumns([section('a', 6), section('b', 2), section('c', 2)]);
  expect(left.map((s) => s.key)).toEqual(['a']);
  expect(right.map((s) => s.key)).toEqual(['b', 'c']);
});

test('a lone section is halved and its second half marked continued', () => {
  const [left, right] = balanceColumns([section('a', 5)]);
  expect(left[0]?.rows).toHaveLength(3);
  expect(right[0]).toMatchObject({ key: 'a:2', continued: true });
  expect(right[0]?.rows).toHaveLength(2);
  expect(balanceColumns([section('b', 1)])[1]).toEqual([]);
});
