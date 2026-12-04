import type { Destination } from '$src/shared/bindings/Destination';
import type { StreamProtocol } from '$src/shared/bindings/StreamProtocol';
import type { MessageKey } from '$src/shared/i18n/types';
import type { Transport } from './Transport';

export const transports: readonly Transport[] = ['rtmp', 'rtmps', 'srt', 'whip'];

export const transportNames: Record<Transport, string> = {
  rtmp: 'RTMP',
  rtmps: 'RTMPS',
  srt: 'SRT',
  whip: 'WHIP',
};

export const transportProtocols: Record<Transport, StreamProtocol> = {
  rtmp: 'rtmp',
  rtmps: 'rtmp',
  srt: 'srt',
  whip: 'whip',
};

/** The scheme typed servers start with. */
export const transportSchemes: Record<Transport, string> = {
  rtmp: 'rtmp://',
  rtmps: 'rtmps://',
  srt: 'srt://',
  whip: 'https://',
};

export const serverLabels: Record<Transport, MessageKey> = {
  rtmp: 'dest.server',
  rtmps: 'dest.server',
  srt: 'dest.serverUrl',
  whip: 'dest.endpoint',
};

export const secretLabels: Record<Transport, MessageKey> = {
  rtmp: 'dest.key',
  rtmps: 'dest.key',
  srt: 'dest.passphrase',
  whip: 'dest.bearer',
};

const acceptedSchemes: Record<StreamProtocol, readonly string[]> = {
  rtmp: [transportSchemes.rtmp, transportSchemes.rtmps],
  srt: [transportSchemes.srt],
  whip: ['http://', transportSchemes.whip],
};

export function transportOf(destination: Destination): Transport {
  if (destination.protocol !== 'rtmp') return destination.protocol;
  return destination.server.trim().toLowerCase().startsWith(transportSchemes.rtmps)
    ? 'rtmps'
    : 'rtmp';
}

/** Whether `server` is an address the protocol of `transport` can connect to. */
export function acceptsServer(transport: Transport, server: string): boolean {
  const lower = server.trim().toLowerCase();
  return acceptedSchemes[transportProtocols[transport]].some(
    (scheme) => lower.startsWith(scheme) && lower.length > scheme.length,
  );
}
