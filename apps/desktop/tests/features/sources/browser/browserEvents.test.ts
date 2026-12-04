import {
  keyEvents,
  mouseButton,
  mouseMove,
  mouseWheel,
  pagePoint,
} from '$src/features/sources/browser/browserEvents';

const area = new DOMRect(100, 50, 400, 300);
const page = { width: 800, height: 600 };
const NONE = { shift: false, control: false, alt: false, meta: false };

test('pointer positions scale to page pixels', () => {
  const event = new MouseEvent('mousemove', { clientX: 300, clientY: 200, shiftKey: true });
  expect(pagePoint(event, area, page)).toEqual({ x: 400, y: 300 });
  expect(pagePoint(event, new DOMRect(0, 0, 0, 0), page)).toEqual({ x: 0, y: 0 });
  expect(mouseMove(event, area, page, true)).toEqual({
    type: 'mouseMove',
    x: 400,
    y: 300,
    leave: true,
    modifiers: { ...NONE, shift: true },
  });
});

test('buttons map to the page and unknown buttons are dropped', () => {
  const right = new MouseEvent('mouseup', { clientX: 100, clientY: 50, button: 2, detail: 2 });
  expect(mouseButton(right, area, page, true)).toEqual({
    type: 'mouseButton',
    x: 0,
    y: 0,
    button: 'right',
    up: true,
    clicks: 2,
    modifiers: NONE,
  });
  expect(mouseButton(new MouseEvent('mousedown', { button: 4 }), area, page, false)).toBeNull();
});

test('wheel deltas scroll the page the same way as the view', () => {
  const wheel = new WheelEvent('wheel', { clientX: 100, clientY: 50, deltaX: 3.4, deltaY: 120 });
  expect(mouseWheel(wheel, area, page)).toMatchObject({ deltaX: -3, deltaY: -120 });
});

test('a printable key types its character; shortcuts and releases do not', () => {
  const a = new KeyboardEvent('keydown', { key: 'a', keyCode: 65 });
  expect(keyEvents(a, false)).toEqual([
    { type: 'key', action: 'down', keyCode: 65, text: '', modifiers: NONE },
    { type: 'key', action: 'char', keyCode: 65, text: 'a', modifiers: NONE },
  ]);
  expect(keyEvents(a, true)).toEqual([
    { type: 'key', action: 'up', keyCode: 65, text: '', modifiers: NONE },
  ]);
  const copy = new KeyboardEvent('keydown', { key: 'c', keyCode: 67, metaKey: true });
  expect(keyEvents(copy, false)).toHaveLength(1);
  expect(
    keyEvents(new KeyboardEvent('keydown', { key: 'Enter', keyCode: 13 }), false),
  ).toHaveLength(1);
});
