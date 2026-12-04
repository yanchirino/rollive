import { fireEvent, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import HotkeysSection from '$src/features/settings/hotkeys/HotkeysSection.svelte';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import { richSetup } from '$tests/support/collection';
import { contentSetup } from '$tests/support/contentSetup';

const pushToTalk = { type: 'source', source: 'mic', action: 'pushToTalk' } as const;
const pushToMute = { type: 'source', source: 'mic', action: 'pushToMute' } as const;
const press = (key: string) => fireEvent.keyDown(window, { key, code: key });

function setupProps(hotkeys: Hotkey[] = [], defaults: Hotkey[] = []) {
  const setup = richSetup();
  const props = $state({
    hotkeys,
    defaults,
    sources: setup.scenes.sources,
    scenes: setup.scenes.scenes,
    transitions: setup.transitions,
  });
  return props;
}

test('groups actions by what they act on', () => {
  render(HotkeysSection, { props: setupProps() });
  const group = (name: string) => screen.getByRole('rowgroup', { name });
  expect(within(group('Emisión y grabación')).getByText('Iniciar emisión')).toBeInTheDocument();
  expect(within(group('Escenas y transiciones')).getByText('Transicionar a programa')).toBeTruthy();
  expect(within(group('Seleccionar escena')).getByText('Pausa')).toBeInTheDocument();
  const quick = group('Transiciones rápidas');
  expect(within(quick).getByText('Corte')).toBeInTheDocument();
  expect(within(quick).getByText('Fundido 300 ms')).toBeInTheDocument();
  expect(within(quick).getByText('Fundido a negro')).toBeInTheDocument();
  expect(within(group('Micrófono')).getByText('Pulsar para hablar')).toBeInTheDocument();
  expect(within(group('Conversación · Cámara')).getByText('Mostrar')).toBeInTheDocument();
  expect(within(group('Conversación · Micrófono')).getByText('Ocultar')).toBeInTheDocument();
});

test('adds, re-records and removes several combinations per action', async () => {
  const props = setupProps([{ target: pushToTalk, bindings: ['F13'] }]);
  render(HotkeysSection, { props });
  const add = screen.getByRole('button', {
    name: 'Añadir combinación · Pulsar para hablar · Micrófono',
  });
  await userEvent.click(add);
  expect(screen.getByText('Pulsa las teclas…')).toBeInTheDocument();
  await fireEvent.keyDown(window, { key: ' ', code: 'Space', altKey: true });
  expect(props.hotkeys).toEqual([{ target: pushToTalk, bindings: ['F13', 'Alt+Space'] }]);
  const edit = screen.getAllByRole('button', {
    name: 'Cambiar atajo de Pulsar para hablar · Micrófono',
  });
  await userEvent.click(edit[0] as HTMLElement);
  await press('F9');
  expect(props.hotkeys).toEqual([{ target: pushToTalk, bindings: ['F9', 'Alt+Space'] }]);
  await userEvent.click(screen.getByRole('button', { name: 'Quitar F9' }));
  await userEvent.click(screen.getByRole('button', { name: 'Quitar ⌥ Space' }));
  expect(props.hotkeys).toEqual([]);
  await userEvent.click(add);
  await press('Shift');
  await press('Escape');
  expect(props.hotkeys).toEqual([]);
  expect(screen.queryByText('Pulsa las teclas…')).not.toBeInTheDocument();
});

test('marks a combination another action already uses', async () => {
  const props = setupProps([{ target: pushToTalk, bindings: ['F13'] }]);
  render(HotkeysSection, { props });
  const mute = screen.getByRole('button', {
    name: 'Añadir combinación · Pulsar para silenciar · Micrófono',
  });
  await userEvent.click(mute);
  await press('F13');
  expect(props.hotkeys).toContainEqual({ target: pushToMute, bindings: ['F13'] });
  expect(
    screen.getAllByRole('img', { name: /Coincide con Pulsar para hablar · Micrófono/ }),
  ).toHaveLength(1);
  expect(screen.getAllByRole('img', { name: /Coincide con/ })).toHaveLength(2);
});

test('filters by group and search, shows an empty state and restores defaults', async () => {
  const defaults: Hotkey[] = [
    { target: { type: 'frontend', action: 'startStreaming' }, bindings: ['F1'] },
  ];
  const props = setupProps([], defaults);
  render(HotkeysSection, { props });
  await userEvent.click(screen.getByRole('button', { name: 'Audio' }));
  expect(screen.queryByRole('rowgroup', { name: 'Emisión y grabación' })).toBeNull();
  expect(screen.getByRole('rowgroup', { name: 'Micrófono' })).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Todos' }));
  await userEvent.type(screen.getByRole('textbox', { name: 'Buscar acción…' }), 'pausa');
  expect(screen.getByRole('rowgroup', { name: 'Seleccionar escena' })).toBeInTheDocument();
  expect(screen.queryByRole('rowgroup', { name: 'Micrófono' })).toBeNull();
  await userEvent.type(screen.getByRole('textbox', { name: 'Buscar acción…' }), 'zzz');
  expect(screen.getByText('Sin resultados')).toBeInTheDocument();
  await userEvent.click(screen.getByRole('button', { name: 'Restablecer' }));
  expect(props.hotkeys).toEqual(defaults);
});

test('media sources and slideshows list their own playback keys under Fuentes', async () => {
  const props = $state({
    hotkeys: [] as Hotkey[],
    defaults: [] as Hotkey[],
    sources: contentSetup().scenes.sources,
  });
  render(HotkeysSection, { props });
  await userEvent.click(screen.getByRole('button', { name: 'Fuentes' }));
  const slides = screen.getByRole('rowgroup', { name: 'Diapositivas' });
  expect(within(slides).getByText('Diapositiva siguiente')).toBeInTheDocument();
  expect(
    within(screen.getByRole('rowgroup', { name: 'Intro' })).getByText('Reiniciar'),
  ).toBeTruthy();
  expect(screen.queryByRole('rowgroup', { name: 'Alertas' })).toBeNull();
  await userEvent.click(
    screen.getByRole('button', {
      name: 'Añadir combinación · Diapositiva siguiente · Diapositivas',
    }),
  );
  await press('F15');
  expect(props.hotkeys).toEqual([
    { target: { type: 'source', source: 'slides', action: 'slideNext' }, bindings: ['F15'] },
  ]);
});
