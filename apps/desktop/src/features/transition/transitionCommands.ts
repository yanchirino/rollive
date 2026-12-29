import { operate } from '$src/shared/ipc/operate';
import type { QuickTransitionId } from '$src/shared/bindings/QuickTransitionId';
import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneTransition } from '$src/shared/bindings/SceneTransition';
import type { Transition } from '$src/shared/bindings/Transition';
import type { TransitionId } from '$src/shared/bindings/TransitionId';
import type { TransitionKind } from '$src/shared/bindings/TransitionKind';
import type { Transitions } from '$src/shared/bindings/Transitions';
import { t } from '$src/shared/i18n/translator.svelte';
import { applySceneCommand, setups } from '../setups/setupStore.svelte';
import { studio } from '../studio/studioStore.svelte';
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
  setups.active = await operate('add_transition', { name, kind: defaultKind(type) });
  const transition = added();
  if (transition) setups.active = await operate('set_current_transition', { id: transition.id });
  return transition;
}

export async function duplicateTransition(
  source: Transition,
  transitions: Transitions,
): Promise<Transition | undefined> {
  const name = uniqueName(transitionLabel(source, t), names(transitions));
  setups.active = await operate('add_transition', { name, kind: source.kind });
  return added();
}

export async function renameTransition(id: TransitionId, name: string): Promise<void> {
  setups.active = await operate('rename_transition', { id, name });
}

export async function configureTransition(id: TransitionId, kind: TransitionKind): Promise<void> {
  setups.active = await operate('configure_transition', { id, kind });
}

export async function removeTransition(id: TransitionId): Promise<TransitionId> {
  setups.active = await operate('remove_transition', { id });
  return setups.active.transitions.current;
}

export function setSceneTransition(
  scene: SceneId,
  transition: SceneTransition | null,
): Promise<void> {
  return applySceneCommand({ op: 'setSceneTransition', scene, transition });
}

export async function runQuickTransition(id: QuickTransitionId): Promise<void> {
  const quick = setups.active?.transitions.quick.find((item) => item.id === id);
  setups.active = await operate('run_quick_transition', { id });
  studio.programBlack = quick?.toBlack ? !studio.programBlack : false;
}

export async function moveTbar(position: number): Promise<void> {
  setups.active = await operate('move_tbar', { position });
}

export async function releaseTbar(position: number): Promise<void> {
  setups.active = await operate('release_tbar', { position });
}
