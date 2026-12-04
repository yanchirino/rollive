import type { Accessibility } from '../bindings/Accessibility';

export const RootFlag = {
  HighContrast: 'data-high-contrast',
  ReduceMotion: 'data-reduce-motion',
  ShowFocus: 'data-show-focus',
} as const;

export const UI_SCALE_VAR = '--ui-scale';
export const CHAT_SCALE_VAR = '--chat-scale';

export function applyAccessibility(root: HTMLElement, prefs: Accessibility): void {
  root.style.setProperty(UI_SCALE_VAR, String(prefs.uiScale));
  root.style.setProperty(CHAT_SCALE_VAR, String(prefs.chatScale));
  root.toggleAttribute(RootFlag.HighContrast, prefs.highContrast);
  root.toggleAttribute(RootFlag.ReduceMotion, prefs.reduceMotion);
  root.toggleAttribute(RootFlag.ShowFocus, prefs.alwaysShowFocus);
}
