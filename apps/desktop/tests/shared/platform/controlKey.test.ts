import { controlKey } from '$src/shared/platform/controlKey';

const keys = { metaKey: true, ctrlKey: false };

afterEach(() => vi.restoreAllMocks());

test('the control modifier is Command on macOS and Ctrl elsewhere', () => {
  vi.spyOn(navigator, 'platform', 'get').mockReturnValue('MacIntel');
  expect(controlKey(keys)).toBe(true);
  expect(controlKey({ metaKey: false, ctrlKey: true })).toBe(false);
  vi.spyOn(navigator, 'platform', 'get').mockReturnValue('Win32');
  expect(controlKey(keys)).toBe(false);
  expect(controlKey({ metaKey: false, ctrlKey: true })).toBe(true);
});
