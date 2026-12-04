import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { apply, rotate, scale, andThen, translate } from '$src/features/transform/Affine';
import { itemArea } from '$src/features/transform/itemArea';
import { itemMatrix } from '$src/features/transform/itemMatrix';
import type { Transform } from '$src/shared/bindings/Transform';

type Point = [number, number];

interface Case {
  name: string;
  transform: Transform;
  source: Point;
  expected: { corners: Point[]; frame: Point[]; content: Point; uv: number[] };
}

/** The layout cases the scene crate's tests check too, so both ports stay identical. */
const CASES = resolve(
  process.cwd(),
  '../crates/rollive-scene/tests/fixtures/item_matrix_cases.json',
);
const UNIT: Point[] = [
  [0, 0],
  [1, 0],
  [0, 1],
  [1, 1],
];

const isPoint = (v: unknown): v is Point =>
  Array.isArray(v) && v.length === 2 && v.every((n) => typeof n === 'number');

function isCase(v: unknown): v is Case {
  if (typeof v !== 'object' || v === null) return false;
  const c = v as Record<string, unknown>;
  const e = c.expected as Record<string, unknown> | undefined;
  return (
    typeof c.name === 'string' &&
    typeof c.transform === 'object' &&
    isPoint(c.source) &&
    Array.isArray(e?.corners) &&
    e.corners.every(isPoint) &&
    Array.isArray(e.frame) &&
    e.frame.every(isPoint) &&
    isPoint(e.content) &&
    Array.isArray(e.uv)
  );
}

function cases(): Case[] {
  const parsed: unknown = JSON.parse(readFileSync(CASES, 'utf8'));
  if (!Array.isArray(parsed) || !parsed.every(isCase)) throw new Error('bad case file');
  return parsed;
}

const near = (got: Point, want: Point) => {
  expect(got[0]).toBeCloseTo(want[0], 1);
  expect(got[1]).toBeCloseTo(want[1], 1);
};

test.each(cases().map((c) => [c.name, c] as const))('%s', (_, c) => {
  const size = { width: c.source[0], height: c.source[1] };
  const m = itemMatrix(c.transform, size);
  const { width, height } = m.content;
  const content: Point[] = [
    [0, 0],
    [width, 0],
    [0, height],
    [width, height],
  ];
  content.forEach((p, i) => near(apply(m.draw, p), c.expected.corners[i] ?? [NaN, NaN]));
  UNIT.forEach((p, i) => near(apply(m.frame, p), c.expected.frame[i] ?? [NaN, NaN]));
  near([width, height], c.expected.content);
  m.uv.forEach((u, i) => expect(u).toBeCloseTo(c.expected.uv[i] ?? NaN, 5));
});

test('affine maps compose', () => {
  const map = [scale(2, 3), rotate(90), translate(10, 0)].reduce(andThen);
  near(apply(map, [1, 1]), [7, 2]);
});

test('the area is the unturned frame placed by its anchor', () => {
  const at = cases().find((c) => c.name === 'rotated box with a centred anchor');
  if (!at) throw new Error('missing case');
  expect(itemArea(at.transform, undefined)).toEqual({ x: 760, y: 440, width: 400, height: 200 });
  const free = { ...at.transform, bounds: 'none' as const };
  expect(itemArea(free, undefined)).toEqual({ x: 960, y: 540, width: 0, height: 0 });
});
