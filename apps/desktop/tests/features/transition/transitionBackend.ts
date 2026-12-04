import type { QuickTransition } from '$src/shared/bindings/QuickTransition';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { Setup } from '$src/shared/bindings/Setup';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import { Command } from '$src/shared/ipc/Command';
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
    [Command.AddTransition]: ({ name, kind }) => {
      tr().list.push({
        id: `new-${++next}`,
        name: String(name),
        kind: plain(kind) as TransitionKind,
      });
      return done();
    },
    [Command.RenameTransition]: ({ id, name }) => {
      const found = tr().list.find((t) => t.id === id);
      if (found) found.name = String(name);
      return done();
    },
    [Command.ConfigureTransition]: ({ id, kind }) => {
      const found = tr().list.find((t) => t.id === id);
      if (found) found.kind = plain(kind) as TransitionKind;
      return done();
    },
    [Command.RemoveTransition]: ({ id }) => {
      tr().list = tr().list.filter((t) => t.id !== id);
      return done();
    },
    [Command.SetCurrentTransition]: ({ id }) => {
      tr().current = String(id);
      return done();
    },
    [Command.SetTransitionDuration]: ({ ms }) => {
      tr().durationMs = Number(ms);
      return done();
    },
    [Command.AddQuickTransition]: ({ transition, durationMs }) => {
      tr().quick.push({
        id: `quick-${++next}`,
        transition: String(transition),
        durationMs: Number(durationMs),
        toBlack: false,
      });
      return done();
    },
    [Command.UpdateQuickTransition]: ({ quick }) => {
      const updated = plain(quick) as QuickTransition;
      tr().quick = tr().quick.map((q) => (q.id === updated.id ? updated : q));
      return done();
    },
    [Command.RemoveQuickTransition]: ({ id }) => {
      tr().quick = tr().quick.filter((q) => q.id !== id);
      return done();
    },
    [Command.RunQuickTransition]: done,
    [Command.MoveTbar]: done,
    [Command.ReleaseTbar]: done,
    [Command.ApplySceneCommand]: ({ command }) => {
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
