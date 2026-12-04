const SIGNALING_PATH = '/ws';
const SECURE = 'https:';

/** The signaling socket lives on the same host that served the page. */
export function signalingUrl(location: Pick<Location, 'protocol' | 'host'>): string {
  const scheme = location.protocol === SECURE ? 'wss' : 'ws';
  return `${scheme}://${location.host}${SIGNALING_PATH}`;
}
