import { GATHER_LIMIT_MS } from './GATHER_LIMIT_MS';

const COMPLETE = 'complete';

/** Resolves once the ICE candidates are in the local description, so no trickle is needed. */
export function gathered(peer: RTCPeerConnection): Promise<void> {
  if (peer.iceGatheringState === COMPLETE) return Promise.resolve();
  return new Promise((resolve) => {
    setTimeout(resolve, GATHER_LIMIT_MS);
    peer.addEventListener('icegatheringstatechange', () => {
      if (peer.iceGatheringState === COMPLETE) resolve();
    });
  });
}
