import type { BrowserEvent } from '$src/shared/bindings/BrowserEvent';
import type { KeyModifiers } from '$src/shared/bindings/KeyModifiers';
import type { MouseButton } from '$src/shared/bindings/MouseButton';
import type { Size } from '../../transform/Size';

const MOUSE_BUTTONS: readonly MouseButton[] = ['left', 'middle', 'right'];
const PRINTABLE_LENGTH = 1;

export function modifiersOf(event: MouseEvent | KeyboardEvent): KeyModifiers {
  return {
    shift: event.shiftKey,
    control: event.ctrlKey,
    alt: event.altKey,
    meta: event.metaKey,
  };
}

/** Where `event` falls on a page of `page` pixels drawn over `area`. */
export function pagePoint(event: MouseEvent, area: DOMRect, page: Size) {
  const scale = (offset: number, span: number, size: number) =>
    span > 0 ? Math.round((offset / span) * size) : 0;
  return {
    x: scale(event.clientX - area.left, area.width, page.width),
    y: scale(event.clientY - area.top, area.height, page.height),
  };
}

export function mouseMove(
  event: MouseEvent,
  area: DOMRect,
  page: Size,
  leave = false,
): BrowserEvent {
  return {
    type: 'mouseMove',
    ...pagePoint(event, area, page),
    leave,
    modifiers: modifiersOf(event),
  };
}

export function mouseButton(
  event: MouseEvent,
  area: DOMRect,
  page: Size,
  up: boolean,
): BrowserEvent | null {
  const button = MOUSE_BUTTONS[event.button];
  if (!button) return null;
  return {
    type: 'mouseButton',
    ...pagePoint(event, area, page),
    button,
    up,
    clicks: Math.max(1, event.detail),
    modifiers: modifiersOf(event),
  };
}

/** The page scrolls the opposite way to DOM wheel deltas. */
export function mouseWheel(event: WheelEvent, area: DOMRect, page: Size): BrowserEvent {
  return {
    type: 'mouseWheel',
    ...pagePoint(event, area, page),
    deltaX: -Math.round(event.deltaX),
    deltaY: -Math.round(event.deltaY),
    modifiers: modifiersOf(event),
  };
}

/** A key going down also types its character, the way pages expect `keypress` to follow. */
export function keyEvents(event: KeyboardEvent, up: boolean): BrowserEvent[] {
  const modifiers = modifiersOf(event);
  const keyCode = event.keyCode;
  const pressed: BrowserEvent = {
    type: 'key',
    action: up ? 'up' : 'down',
    keyCode,
    text: '',
    modifiers,
  };
  const typed = !up && event.key.length === PRINTABLE_LENGTH && !event.ctrlKey && !event.metaKey;
  return typed
    ? [pressed, { type: 'key', action: 'char', keyCode, text: event.key, modifiers }]
    : [pressed];
}
