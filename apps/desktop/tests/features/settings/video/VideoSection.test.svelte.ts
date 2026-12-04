import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import VideoSection from '$src/features/settings/video/VideoSection.svelte';
import type { SettingsDraft } from '$src/features/settings/SettingsDraft';
import { Command } from '$src/shared/ipc/Command';
import { fakeBackend } from '$tests/support/backend';
import { draftOf } from '$tests/support/draft';
import { setup } from '$tests/support/fixtures';
import { typeInto } from '$tests/support/typeInto';

function draft(num: number, den: number): SettingsDraft {
  const base = setup('A');
  return draftOf({ ...base, video: { ...base.video, frameRate: { num, den } } });
}

test('resolutions are free and the output may exceed the base', async () => {
  const props = $state({ draft: draft(60, 1) });
  render(VideoSection, { props });
  await typeInto('Ancho · Resolución de salida', '99999');
  await typeInto('Alto · Resolución de salida', '2160');
  await typeInto('Ancho · Resolución base (lienzo)', 'x');
  expect(props.draft.video).toMatchObject({
    baseWidth: 2,
    outputWidth: 16384,
    outputHeight: 2160,
  });
  await userEvent.selectOptions(screen.getByLabelText('Filtro de escalado'), 'lanczos');
  expect(props.draft.video.scaleFilter).toBe('lanczos');
});

test('the frame rate is chosen as common, integer or fraction', async () => {
  fakeBackend({ [Command.CommonFrameRates]: () => [{ num: 30000, den: 1001 }] });
  const props = $state({ draft: draft(48, 1) });
  render(VideoSection, { props });
  const integer = await screen.findByRole('radio', { name: 'Entero' });
  await vi.waitFor(() => expect(integer).toBeChecked());
  await typeInto('Entero', '500');
  expect(props.draft.video).toMatchObject({ frameRate: { num: 120, den: 1 } });
  await userEvent.click(screen.getByRole('radio', { name: 'Fracción' }));
  await typeInto('Numerador', '24000');
  await typeInto('Denominador', '1001');
  expect(screen.getByText('23,98 fps')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('radio', { name: 'Común' }));
  expect(props.draft.video).toMatchObject({ frameRate: { num: 30000, den: 1001 } });
  expect(screen.getByLabelText('Común')).toHaveDisplayValue('29,97 fps');
  await userEvent.click(screen.getByRole('radio', { name: 'Fracción' }));
  await userEvent.click(screen.getByRole('radio', { name: 'Entero' }));
  expect(props.draft.video).toMatchObject({ frameRate: { num: 30, den: 1 } });
});
