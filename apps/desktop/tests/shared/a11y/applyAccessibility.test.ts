import {
  applyAccessibility,
  CHAT_SCALE_VAR,
  RootFlag,
  UI_SCALE_VAR,
} from '$src/shared/a11y/applyAccessibility';

test('applies accessibility preferences to root', () => {
  const root = document.createElement('html');
  applyAccessibility(root, {
    uiScale: 1.25,
    chatScale: 1.5,
    highContrast: true,
    reduceMotion: true,
    alwaysShowFocus: false,
  });
  expect(root.style.getPropertyValue(UI_SCALE_VAR)).toBe('1.25');
  expect(root.style.getPropertyValue(CHAT_SCALE_VAR)).toBe('1.5');
  expect(root).toHaveAttribute(RootFlag.HighContrast);
  expect(root).toHaveAttribute(RootFlag.ReduceMotion);
  expect(root).not.toHaveAttribute(RootFlag.ShowFocus);
});
