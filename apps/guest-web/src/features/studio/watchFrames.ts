import { STALL_MS } from './STALL_MS';

/**
 * Reports whether `video` keeps receiving frames. A sender that stops leaves the track live
 * with its last frame frozen, so only the missing frames tell.
 */
export function watchFrames(video: HTMLVideoElement, onchange: (flowing: boolean) => void) {
  let last = performance.now();
  let flowing = true;
  let request = 0;
  const frame = () => {
    last = performance.now();
    if (!flowing) onchange((flowing = true));
    request = video.requestVideoFrameCallback(frame);
  };
  request = video.requestVideoFrameCallback(frame);
  const timer = setInterval(() => {
    if (flowing && performance.now() - last > STALL_MS) onchange((flowing = false));
  }, STALL_MS / 4);
  return () => {
    clearInterval(timer);
    video.cancelVideoFrameCallback(request);
  };
}
