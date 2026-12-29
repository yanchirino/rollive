import type { QuickTransition } from '$src/shared/bindings/QuickTransition';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { Setup } from '$src/shared/bindings/Setup';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import { setups } from '$src/features/setups/setupStore.svelte';
import { fakeBackend, type Handlers } from '$tests/support/backend';
import { richSetup } from '$tests/support/collection';

/** Copies across the IPC boundary, as the real backend does by serialising. */
const plain = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** A fake backend that keeps one setup and applies the transition commands to it. */
export function transitionBackend(start: Setup = richSetup(), extra: Handlers = {}) {
  const state = { setup: structuredClone(start) };
  setups.active = state.setup;
  const tr = () => state.setup.transitions;
  const done = () => plain(state.setup);
  let next = 0;
  const backend = fakeBackend({
    ['add_transition']: ({ name, kind }) => {
      tr().list.push({
        id: `new-${++next}`,
        name: String(name),
        kind: plain(kind) as TransitionKind,
      });
      return done();
    },
    ['rename_transition']: ({ id, name }) => {
      const found = tr().list.find((t) => t.id === id);
      if (found) found.name = String(name);
      return done();
    },
    ['configure_transition']: ({ id, kind }) => {
      const found = tr().list.find((t) => t.id === id);
      if (found) found.kind = plain(kind) as TransitionKind;
      return done();
    },
    ['remove_transition']: ({ id }) => {
      const removed = tr().list.find((t) => t.id === id);
      const fade = tr().list.find((t) => t.kind.type === 'fade')?.id ?? 'fade';
      tr().list = tr().list.filter((t) => t.id !== id);
      if (tr().current === id) tr().current = fade;
      for (const quick of tr().quick) {
        if (quick.transition === id) {
          quick.transition =
            removed?.kind.type === 'cut' ? '00000000-0000-0000-0000-000000000000' : fade;
        }
      }
      for (const scene of state.setup.scenes.scenes) {
        if (scene.transition && scene.transition.id === id) scene.transition.id = fade;
      }
      return done();
    },
    ['set_current_transition']: ({ id }) => {
      tr().current = String(id);
      return done();
    },
    ['set_transition_duration']: ({ ms }) => {
      tr().durationMs = Number(ms);
      return done();
    },
    ['add_quick_transition']: ({ transition, durationMs }) => {
      tr().quick.push({
        id: `quick-${++next}`,
        transition: String(transition),
        durationMs: Number(durationMs),
        toBlack: false,
      });
      return done();
    },
    ['update_quick_transition']: ({ quick }) => {
      const updated = plain(quick) as QuickTransition;
      tr().quick = tr().quick.map((q) => (q.id === updated.id ? updated : q));
      return done();
    },
    ['remove_quick_transition']: ({ id }) => {
      tr().quick = tr().quick.filter((q) => q.id !== id);
      return done();
    },
    ['run_quick_transition']: done,
    ['move_tbar']: done,
    ['release_tbar']: done,
    ['apply_scene_command']: ({ command }) => {
      const cmd = command as SceneCommand;
      if (cmd.op === 'setSceneTransition') {
        const scene = state.setup.scenes.scenes.find((s) => s.id === cmd.scene);
        if (scene) scene.transition = plain(cmd.transition);
      }
      return done();
    },
    ...extra,
  });
  return { ...backend, state };
}
