import type { QuickTransition } from '$src/shared/bindings/QuickTransition';
import type { QuickTransitionId } from '$src/shared/bindings/QuickTransitionId';
import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneTransition } from '$src/shared/bindings/SceneTransition';
import type { Transition } from '$src/shared/bindings/Transition';
import type { TransitionId } from '$src/shared/bindings/TransitionId';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import type { Transitions } from '$src/shared/bindings/Transitions';
import { t } from '$src/shared/i18n/translator.svelte';
import { Command } from '$src/shared/ipc/Command';
import { call } from '$src/shared/ipc/call';
import { applySceneCommand, setups } from '../setups/setupStore.svelte';
import type { AddableKind } from './ADDABLE_KINDS';
import { defaultKind } from './defaultKind';
import { kindLabel, transitionLabel } from './transitionLabel';
import { uniqueName } from './uniqueName';

const names = (transitions: Transitions) => transitions.list.map((tr) => transitionLabel(tr, t));

function added(): Transition | undefined {
  return setups.active?.transitions.list.at(-1);
}

/** Adds a transition named after its kind and makes it the current one. */
export async function addTransition(
  type: AddableKind,
  transitions: Transitions,
): Promise<Transition | undefined> {
  const name = uniqueName(t(kindLabel(type)), names(transitions));
  setups.active = await call(Command.AddTransition, { name, kind: defaultKind(type) });
  const transition = added();
  if (transition) setups.active = await call(Command.SetCurrentTransition, { id: transition.id });
  return transition;
}

export async function duplicateTransition(
  source: Transition,
  transitions: Transitions,
): Promise<Transition | undefined> {
  const name = uniqueName(transitionLabel(source, t), names(transitions));
  setups.active = await call(Command.AddTransition, { name, kind: source.kind });
  return added();
}

export async function renameTransition(id: TransitionId, name: string): Promise<void> {
  setups.active = await call(Command.RenameTransition, { id, name });
}

export async function configureTransition(id: TransitionId, kind: TransitionKind): Promise<void> {
  setups.active = await call(Command.ConfigureTransition, { id, kind });
}

export async function removeTransition(id: TransitionId): Promise<void> {
  setups.active = await call(Command.RemoveTransition, { id });
}

export function setSceneTransition(
  scene: SceneId,
  transition: SceneTransition | null,
): Promise<void> {
  return applySceneCommand({ op: 'setSceneTransition', scene, transition });
}

/** A quick transition to black still names the transition it fades with. */
export async function addQuickTransition(
  transition: TransitionId,
  durationMs: number,
  toBlack: boolean,
): Promise<void> {
  setups.active = await call(Command.AddQuickTransition, { transition, durationMs });
  const quick = setups.active.transitions.quick.at(-1);
  if (toBlack && quick) await updateQuickTransition({ ...quick, toBlack });
}

export async function updateQuickTransition(quick: QuickTransition): Promise<void> {
  setups.active = await call(Command.UpdateQuickTransition, { quick });
}

export async function removeQuickTransition(id: QuickTransitionId): Promise<void> {
  setups.active = await call(Command.RemoveQuickTransition, { id });
}

export async function runQuickTransition(id: QuickTransitionId): Promise<void> {
  setups.active = await call(Command.RunQuickTransition, { id });
}

export async function moveTbar(position: number): Promise<void> {
  setups.active = await call(Command.MoveTbar, { position });
}

export async function releaseTbar(position: number): Promise<void> {
  setups.active = await call(Command.ReleaseTbar, { position });
}
