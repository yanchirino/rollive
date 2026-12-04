export const DeviceKind = {
  Mic: 'audioinput',
  Speaker: 'audiooutput',
  Camera: 'videoinput',
} as const;

export type DeviceKind = (typeof DeviceKind)[keyof typeof DeviceKind];
