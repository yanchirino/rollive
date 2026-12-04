import { PERCENT } from '$src/shared/units/units';
import { ZOOM_LEVELS } from './ZOOM_LEVELS';

/** The next fixed level above (`up`) or below the current scale, staying at the ends. */
export function stepZoom(scale: number, up: boolean): number {
  const percent = scale * PERCENT;
  const next = up
    ? ZOOM_LEVELS.find((level) => level > percent + Number.EPSILON)
    : [...ZOOM_LEVELS].reverse().find((level) => level < percent - Number.EPSILON);
  return next ?? (up ? (ZOOM_LEVELS.at(-1) ?? PERCENT) : (ZOOM_LEVELS[0] ?? PERCENT));
}
