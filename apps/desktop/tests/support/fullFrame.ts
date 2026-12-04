import { boxTransform } from '$src/features/transform/boxTransform';

/** A transform covering the whole 1920×1080 canvas. */
export const FULL_FRAME = boxTransform(0, 0, 1920, 1080);
