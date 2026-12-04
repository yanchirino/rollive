/** Resolves after the next animation frame. */
export const nextFrame = () => new Promise((resolve) => requestAnimationFrame(resolve));
