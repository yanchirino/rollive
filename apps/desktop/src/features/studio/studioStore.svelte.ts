import { operate } from '$src/shared/ipc/operate';
import type { Platform } from '$src/shared/bindings/Platform';
import type { SceneId } from '$src/shared/bindings/SceneId';
import type { SceneItemId } from '$src/shared/bindings/SceneItemId';
import { PropertiesTab } from '../sources/properties/PropertiesTab';
import { SettingsSection } from '../settings/SettingsSection';
import { applySceneCommand, setups } from '../setups/setupStore.svelte';
import { StudioCanvas } from './StudioCanvas';
import { View } from './View';

interface StudioState {
  view: View;
  studioMode: boolean;
  programBlack: boolean;
  canvas: StudioCanvas;
  /** Scene item whose properties dialog is open. */
  propertiesScene: SceneId;
  propertiesItem: SceneItemId;
  propertiesTab: PropertiesTab;
  settingsSection: SettingsSection;
  /** Platform whose stream key editor opens with the settings. */
  settingsPlatform: Platform | null;
}

export const studio = $state<StudioState>({
  view: View.Studio,
  studioMode: false,
  programBlack: false,
  canvas: StudioCanvas.Main,
  propertiesScene: '',
  propertiesItem: '',
  propertiesTab: PropertiesTab.Filters,
  settingsSection: SettingsSection.General,
  settingsPlatform: null,
});

export function openProperties(
  scene: SceneId,
  item: SceneItemId,
  tab: PropertiesTab = PropertiesTab.Filters,
): void {
  studio.propertiesScene = scene;
  studio.propertiesItem = item;
  studio.propertiesTab = tab;
  studio.view = View.SourceProperties;
}

export function openView(view: View): void {
  studio.settingsSection = SettingsSection.General;
  studio.view = view;
}

export function openSettings(section: SettingsSection, platform: Platform | null = null): void {
  studio.settingsSection = section;
  studio.settingsPlatform = platform;
  studio.view = View.Settings;
}

export function closeView(): void {
  studio.view = View.Studio;
}

/**
 * Leaving studio mode puts the live scene itself back on air, dropping the program's copy. The
 * mode is remembered for the next time the app opens.
 */
export function toggleStudioMode(): void {
  studio.studioMode = !studio.studioMode;
  if (!studio.studioMode) studio.programBlack = false;
  void operate('set_studio_mode', { enabled: studio.studioMode });
  const program = setups.active?.scenes.program;
  if (!studio.studioMode && program) void applySceneCommand({ op: 'setProgram', scene: program });
}
