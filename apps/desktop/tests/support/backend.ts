import { mockConvertFileSrc, mockIPC } from '@tauri-apps/api/mocks';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import type { Operation } from '$src/shared/bindings/OperationMap';
import { Command } from '$src/shared/ipc/Command';
import { INVOKE_OPERATION } from '$src/shared/ipc/operate';
import { PluginCommand } from './PluginCommand';
import { IDLE_RECORDING, IDLE_STREAMING, UNAVAILABLE_CAMERA } from './statuses';
import { systemStats } from './systemStats';

export const DEFAULT_PREFS: AppPrefs = {
  locale: 'es',
  accessibility: {
    uiScale: 1,
    chatScale: 1,
    highContrast: false,
    reduceMotion: false,
    alwaysShowFocus: false,
  },
  activeSetup: null,
  guestDomain: '',
  studioMode: false,
  logLevel: 'info',
  remote: { enabled: false, port: 4455 },
  mcpEnabled: false,
  monitorDevice: '',
  studio: { sceneDuplication: true, editProperties: false, swapScenes: true },
  multiview: { layout: 'horizontalTop8', labels: true, safeArea: true, clickToSwitch: true },
  disabledExtensions: [],
  updates: { autoCheck: true },
  featured: { seconds: 10, untilRemoved: false },
  destinations: [],
};
export const COMMON_FRAME_RATES = [
  { num: 24000, den: 1001 },
  { num: 25, den: 1 },
  { num: 30000, den: 1001 },
  { num: 30, den: 1 },
  { num: 60, den: 1 },
];

export type Handler = (args: Record<string, unknown>) => unknown;
export type Handlers = Partial<Record<Command | PluginCommand | Operation, Handler>>;

export interface Call {
  command: string;
  args: Record<string, unknown>;
}

/** The arguments of every call to `command`, in order. */
export const argsOf = (calls: readonly Call[], command: Command | PluginCommand | Operation) =>
  calls.filter((c) => c.command === command).map((c) => c.args);

/** The scene commands applied, in order. */
export const sceneCommands = (calls: readonly Call[]) =>
  argsOf(calls, 'apply_scene_command').map((args) => args.command as SceneCommand);

/** Fake backend: records calls and answers each command with its handler. */
export function fakeBackend(handlers: Handlers) {
  const calls: Call[] = [];
  const all: Partial<Record<string, Handler>> = {
    [Command.SetPreviewLayers]: () => null,
    ['recording_status']: () => IDLE_RECORDING,
    ['streaming_status']: () => IDLE_STREAMING,
    ['chat_accounts']: () => [],
    ['chat_history']: () => [],
    ['default_hotkeys']: () => [],
    ['app_prefs']: () => DEFAULT_PREFS,
    ['virtual_camera_status']: () => UNAVAILABLE_CAMERA,
    ['set_app_prefs']: () => null,
    ['update_overview']: () => ({ currentVersion: '0.1.0', configured: false }),
    ['set_studio_mode']: () => null,
    ['close_guests']: () => null,
    ['apply_broadcast']: () => [],
    ['oauth_platforms']: () => [],
    ['unreadable_transitions']: () => [],
    ['video_encoders']: () => ['x264', 'videoToolboxH264', 'videoToolboxHevc', 'proRes'],
    ['common_frame_rates']: () => COMMON_FRAME_RATES,
    ['source_sizes']: () => [],
    ['available_filters']: () => [],
    ['extensions']: () => [],
    ['list_audio_outputs']: () => [{ id: 'airpods', name: 'AirPods Pro' }],
    ['list_displays']: () => [],
    ['list_applications']: () => [{ name: 'Pages', bundleId: 'com.apple.iWork.Pages' }],
    ['stopped_captures']: () => [],
    ['screen_denied']: () => false,
    ['capture_audio_sources']: () => [],
    ['nvidia_audio_available']: () => false,
    ['media_statuses']: () => [],
    ['browser_available']: () => true,
    ['featured_status']: () => ({ current: null, waiting: [], remainingMs: null }),
    ['list_fonts']: () => [],
    ['list_monitors']: () => [],
    ['set_tile_labels']: () => null,
    ['multiview_layout_cells']: () => [],
    ['system_stats']: () => systemStats(),
    [PluginCommand.ShortcutUnregisterAll]: () => null,
    [PluginCommand.ShortcutRegister]: () => null,
    [PluginCommand.EventListen]: () => 1,
    [PluginCommand.EventUnlisten]: () => null,
    ...handlers,
  };
  mockConvertFileSrc('macos');
  mockIPC((invoked, args) => {
    const raw = (args ?? {}) as Record<string, unknown>;
    const operation = invoked === INVOKE_OPERATION;
    const command = operation ? String(raw.name) : invoked;
    const payload = (operation ? raw.args : raw) as Record<string, unknown>;
    calls.push({ command, args: payload });
    const handler = all[command];
    if (!handler) throw new Error(`unhandled command ${command}`);
    return handler(payload);
  });
  return { calls };
}
