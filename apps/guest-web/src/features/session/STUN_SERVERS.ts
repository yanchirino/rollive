/** Cloudflare's public STUN; TURN needs per-session credentials from a Cloudflare key. */
export const STUN_SERVERS: RTCIceServer[] = [{ urls: 'stun:stun.cloudflare.com:3478' }];
