/** WebKit's own trackpad gesture event; other engines send a pinch as Ctrl+wheel. */
interface GestureEvent extends UIEvent {
  readonly scale: number;
  readonly clientX: number;
  readonly clientY: number;
}

export interface Pinch {
  factor: number;
  clientX: number;
  clientY: number;
}

/** Reports each step of a WebKit trackpad pinch. A handler that returns false leaves it to the
 * elements around. */
export function pinch(node: HTMLElement, onpinch: (step: Pinch) => boolean) {
  let last = 1;
  const start = (event: Event) => {
    event.preventDefault();
    last = 1;
  };
  const change = (event: Event) => {
    event.preventDefault();
    const { scale, clientX, clientY } = event as GestureEvent;
    if (onpinch({ factor: scale / last, clientX, clientY })) event.stopPropagation();
    last = scale;
  };
  node.addEventListener('gesturestart', start);
  node.addEventListener('gesturechange', change);
  return {
    destroy() {
      node.removeEventListener('gesturestart', start);
      node.removeEventListener('gesturechange', change);
    },
  };
}
