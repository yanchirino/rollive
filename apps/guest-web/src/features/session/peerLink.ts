/** The live connection, shared so a device change can swap what it sends. */
export const peerLink: { peer: RTCPeerConnection | null } = { peer: null };
