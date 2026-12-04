/**
 * Longest wait for ICE candidates. The studio answers with its own address and learns the guest's
 * from the first connectivity check, so late candidates (unreachable interfaces, slow STUN) are
 * not worth delaying the call for.
 */
export const GATHER_LIMIT_MS = 1000;
