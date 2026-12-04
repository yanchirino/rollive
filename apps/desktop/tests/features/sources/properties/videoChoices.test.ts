import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import {
  availableFilters,
  loadAvailableFilters,
} from '$src/features/sources/properties/availableFilters.svelte';
import FilterOptions from '$src/features/sources/properties/FilterOptions.svelte';
import {
  keyChoiceOf,
  resolutionKey,
  resolutionOptions,
} from '$src/features/sources/properties/videoChoices';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';

test('scale resolutions round-trip through their select keys and keep a custom size', () => {
  expect(resolutionKey({ type: 'none' })).toBe('none');
  expect(resolutionKey({ type: 'aspect', width: 16, height: 9 })).toBe('aspect:16:9');
  expect(resolutionKey({ type: 'size', width: 1920, height: 1080 })).toBe('size:1920x1080');
  const odd = { type: 'size' as const, width: 1000, height: 500 };
  expect(resolutionOptions(odd).at(-1)).toEqual(odd);
  expect(resolutionOptions({ type: 'base' })).toHaveLength(13);
  expect(keyChoiceOf({ custom: 1 })).toBe('custom');
  expect(keyChoiceOf('blue')).toBe('blue');
});

test('scale, colour correction swatches and hardware-only modes edit their settings', async () => {
  const onedit = vi.fn();
  const { rerender } = render(FilterOptions, {
    kind: {
      type: 'scale',
      sampling: 'bicubic',
      resolution: { type: 'none' },
      undistort: false,
    },
    onedit,
  });
  await userEvent.selectOptions(screen.getByLabelText('Filtro de escalado'), 'lanczos');
  await userEvent.selectOptions(screen.getByLabelText('Resolución'), 'size:1280x720');
  await userEvent.click(screen.getByRole('switch', { name: 'Sin distorsión' }));
  await rerender({
    kind: {
      type: 'colorCorrection',
      gamma: 0,
      contrast: 0,
      brightness: 0,
      saturation: 0,
      hueShift: 0,
      opacity: 1,
      multiply: 0xffffffff,
      add: 0x000000ff,
    },
    onedit,
  });
  await fireEvent.change(screen.getByLabelText('Sumar color'), { target: { value: '#102030' } });
  await rerender({
    kind: { type: 'backgroundRemoval', mode: 'quality', threshold: 1, processingInterval: 1 },
    onedit,
  });
  await userEvent.selectOptions(screen.getByLabelText('Modo'), 'performance');
  await rerender({
    kind: { type: 'sdrOnHdr', gamma: 'srgb', sdrWhiteLevelNits: 300, power: 2.4 },
    onedit,
  });
  await userEvent.selectOptions(screen.getByLabelText('Gamma'), 'power');
  await rerender({
    kind: {
      type: 'hdrTonemap',
      transform: 'sdrReinhard',
      sdrWhiteLevelNits: 300,
      hdrInputMaximumNits: 4000,
      hdrOutputMaximumNits: 1000,
      sdrInputMaximumNits: 1000,
      sdrOutputMaximumNits: 300,
    },
    onedit,
  });
  await userEvent.selectOptions(screen.getByLabelText('Transformación'), 'hdrMaxRgb');
  expect(onedit.mock.calls.map(([change]) => change)).toEqual([
    { sampling: 'lanczos' },
    { resolution: { type: 'size', width: 1280, height: 720 } },
    { undistort: true },
    { add: 0x102030ff },
    { mode: 'performance' },
    { gamma: 'power' },
    { transform: 'hdrMaxRgb' },
  ]);
});

test('the add menu offers what the backend reports as available', async () => {
  fakeBackend({ [Command.AvailableFilters]: () => ['sharpen', 'gain'] });
  await loadAvailableFilters();
  expect([...availableFilters]).toEqual(['sharpen', 'gain']);
});
