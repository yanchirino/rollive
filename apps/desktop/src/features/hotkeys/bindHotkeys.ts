import { isTypingTarget } from '$src/shared/dom/isTypingTarget';
import { register, unregisterAll } from '@tauri-apps/plugin-global-shortcut';
import type { Hotkey } from '$src/shared/bindings/Hotkey';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { KeyCombo } from '$src/shared/bindings/KeyCombo';
import type { SourceHotkey } from '$src/shared/bindings/SourceHotkey';
import type { SourceId } from '$src/shared/bindings/SourceId';
import { acceleratorOf } from './accelerator';
import { hotkeyInfo } from './hotkeyCatalog';
import { HotkeyScope } from './HotkeyScope';
import { combosOf, targetsFor } from './targetsFor';
import type { Push } from '$src/shared/bindings/Push';
import { setPush } from '../mixer/setPush';

type Run = (targets: HotkeyTarget[]) => void;

const PRESSED = 'Pressed';
/** Source hotkeys that act while held, so they react to the key going down and up. */
const HOLD_ACTIONS: Partial<Record<SourceHotkey, Push>> = {
  pushToTalk: 'talk',
  pushToMute: 'mute',
};

function held(target: HotkeyTarget): [Push, SourceId] | null {
  if (target.type !== 'source') return null;
  const push = HOLD_ACTIONS[target.action];
  return push ? [push, target.source] : null;
}

/**
 * Combinations that listen even while Rollive is in the background: those of any global
 * action. Every action sharing one runs from there too, so a press runs them all.
 */
export function globalCombos(hotkeys: readonly Hotkey[]): KeyCombo[] {
  return combosOf(hotkeys).filter((combo) =>
    targetsFor(combo, hotkeys).some((t) => hotkeyInfo(t).scope === HotkeyScope.Global),
  );
}

/** Registers the global shortcuts again; a combination the system holds is skipped. */
export async function bindGlobalHotkeys(hotkeys: readonly Hotkey[], run: Run): Promise<void> {
  await unregisterAll();
  for (const combo of globalCombos(hotkeys)) {
    const targets = targetsFor(combo, hotkeys);
    const instant = targets.filter((t) => !held(t));
    await register(combo, (event) => {
      const pressed = event.state === PRESSED;
      for (const target of targets) {
        const hold = held(target);
        if (hold) void setPush(hold[0], hold[1], pressed);
      }
      if (pressed && instant.length > 0) run(instant);
    }).catch(() => undefined);
  }
}

/** Handles app-scope combinations while Rollive has focus; typing in a field is left alone. */
export function appHotkey(event: KeyboardEvent, hotkeys: readonly Hotkey[], run: Run): boolean {
  if (event.defaultPrevented || isTypingTarget(event.target)) return false;
  const pressed = acceleratorOf(event);
  if (!pressed || globalCombos(hotkeys).includes(pressed)) return false;
  const targets = targetsFor(pressed, hotkeys).filter((t) => !held(t));
  if (targets.length === 0) return false;
  event.preventDefault();
  run(targets);
  return true;
}
