import { cssColor } from '$src/features/canvas/cssColor';
import { WINDOW_TOKEN, previewLayer, syncLayers } from '$src/features/canvas/previewLayers';
import { Command } from '$src/shared/ipc/Command';
import { LAYER_CLIP, LAYER_HOST } from '$src/shared/ui/layerMarks';
import { argsOf, fakeBackend } from '$tests/support/backend';
import { nextFrame } from '$tests/support/nextFrame';

test('reads hex tokens as packed rgba', () => {
  expect(cssColor(WINDOW_TOKEN)).toBe(0x0b0d10ff);
  expect(() => cssColor('--missing-token')).toThrow('--missing-token');
});

test('sends window fill, fills and canvases in paint order', async () => {
  const { calls } = fakeBackend({});
  const program = document.createElement('div');
  const stage = document.createElement('div');
  const programLayer = previewLayer(program, () => ({ type: 'program' }));
  const stageLayer = previewLayer(stage, () => ({ type: 'fill', rgba: 1 }));
  syncLayers();
  await nextFrame();
  const sent = argsOf(calls, Command.SetPreviewLayers).at(-1)?.layers as {
    kind: { type: string };
  }[];
  expect(sent.map((l) => l.kind.type)).toEqual(['fill', 'fill', 'program']);
  programLayer.destroy();
  stageLayer.destroy();
  await nextFrame();
  const after = argsOf(calls, Command.SetPreviewLayers).at(-1)?.layers as unknown[];
  expect(after).toHaveLength(1);
});

test('an overlay hosting a native layer gets a hole and hides layers behind it', async () => {
  const { calls } = fakeBackend({});
  const host = document.createElement('div');
  host.setAttribute(LAYER_HOST, '');
  const focus = document.createElement('div');
  const fill = document.createElement('div');
  host.append(focus, fill);
  document.body.append(host);
  focus.getBoundingClientRect = () => new DOMRect(10, 20, 300, 200);
  const focusLayer = previewLayer(focus, () => ({ type: 'focus', source: 'cam' }));
  const fillLayer = previewLayer(fill, () => ({ type: 'fill', rgba: 1 }));
  const behind = document.createElement('div');
  const behindLayer = previewLayer(behind, () => ({ type: 'program' }));
  await nextFrame();
  expect(host.dataset.hole).toBe('');
  expect(host.style.getPropertyValue('--hole-w')).toBe('300px');
  syncLayers();
  await nextFrame();
  const sent = argsOf(calls, Command.SetPreviewLayers).at(-1)?.layers as {
    kind: { type: string };
  }[];
  expect(sent.map((l) => l.kind.type)).toEqual(['fill', 'fill', 'focus']);
  focus.getBoundingClientRect = () => new DOMRect(10, -80, 300, 200);
  host.dispatchEvent(new Event('scroll'));
  await nextFrame();
  expect(host.style.getPropertyValue('--hole-y')).toBe('-80px');
  behindLayer.destroy();
  focusLayer.destroy();
  await nextFrame();
  expect(host.dataset.hole).toBeUndefined();
  fillLayer.destroy();
  host.remove();
});

test('a window opened inside another punches the hole through both backdrops', async () => {
  const outer = document.createElement('div');
  const inner = document.createElement('div');
  const page = document.createElement('div');
  outer.setAttribute(LAYER_HOST, '');
  inner.setAttribute(LAYER_HOST, '');
  inner.append(page);
  outer.append(inner);
  document.body.append(outer);
  page.getBoundingClientRect = () => new DOMRect(40, 60, 800, 600);
  const layer = previewLayer(page, () => ({ type: 'focus', source: 'page' }));
  await nextFrame();
  for (const host of [outer, inner]) {
    expect(host.dataset.hole).toBe('');
    expect(host.style.getPropertyValue('--hole-x')).toBe('40px');
  }
  layer.destroy();
  outer.remove();
});

test('a layer inside a clipping container reports the visible part', async () => {
  const { calls } = fakeBackend({});
  const clip = document.createElement('div');
  clip.setAttribute(LAYER_CLIP, '');
  const node = document.createElement('div');
  clip.append(node);
  document.body.append(clip);
  const layer = previewLayer(node, () => ({ type: 'program' }));
  syncLayers();
  await nextFrame();
  const sent = argsOf(calls, Command.SetPreviewLayers).at(-1)?.layers as { clip?: object }[];
  expect(sent.at(-1)?.clip).toEqual({ x: 0, y: 0, width: 0, height: 0 });
  layer.destroy();
  clip.remove();
});
