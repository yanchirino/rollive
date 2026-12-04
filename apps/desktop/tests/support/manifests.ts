import type { Manifest } from '$src/shared/bindings/Manifest';

export const GRADIENT: Manifest = {
  abi: 1,
  id: 'rollive.gradient',
  name: 'Degradado',
  version: '1.0.0',
  kind: { type: 'source', width: 1280, height: 720, fps: 30 },
  properties: [
    { key: 'from', label: 'Color inicial', control: { type: 'color', default: 0x2563ebff } },
    {
      key: 'speed',
      label: 'Velocidad',
      control: { type: 'number', min: 0, max: 2, step: 0.05, default: 0.25 },
    },
    { key: 'vertical', label: 'Vertical', control: { type: 'toggle', default: false } },
    { key: 'shape', label: 'Forma', control: { type: 'choice', options: ['A', 'B'], default: 1 } },
  ],
};

export const INVERT: Manifest = {
  abi: 1,
  id: 'rollive.invert',
  name: 'Invertir',
  version: '1.0.0',
  kind: { type: 'filter' },
  properties: [
    {
      key: 'amount',
      label: 'Cantidad',
      control: { type: 'number', min: 0, max: 1, step: 0.01, default: 1 },
    },
  ],
};
