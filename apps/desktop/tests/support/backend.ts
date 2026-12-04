import { mockIPC } from '@tauri-apps/api/mocks';
import type { AppPrefs } from '$src/shared/bindings/AppPrefs';
import type { SceneCommand } from '$src/shared/bindings/SceneCommand';
import { Command } from '$src/shared/ipc/Command';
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
  monitorDevice: '',
  studio: { sceneDuplication: true, editProperties: false, swapScenes: true },
  multiview: { layout: 'horizontalTop8', labels: true, safeArea: true, clickToSwitch: true },
  disabledExtensions: [],
  updates: { autoCheck: true },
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
export type Handlers = Partial<Record<Command | PluginCommand, Handler>>;

export interface Call {
  command: string;
  args: Record<string, unknown>;
}

/** The arguments of every call to `command`, in order. */
export const argsOf = (calls: readonly Call[], command: Command | PluginCommand) =>
  calls.filter((c) => c.command === command).map((c) => c.args);

/** The scene commands applied, in order. */
export const sceneCommands = (calls: readonly Call[]) =>
  argsOf(calls, Command.ApplySceneCommand).map((args) => args.command as SceneCommand);

/** Fake backend: records calls and answers each command with its handler. */
export function fakeBackend(handlers: Handlers) {
  const calls: Call[] = [];
  const all: Partial<Record<string, Handler>> = {
    [Command.SetPreviewLayers]: () => null,
    [Command.RecordingStatus]: () => IDLE_RECORDING,
    [Command.StreamingStatus]: () => IDLE_STREAMING,
    [Command.ChatAccounts]: () => [],
    [Command.DefaultHotkeys]: () => [],
    [Command.AppPrefs]: () => DEFAULT_PREFS,
    [Command.VirtualCameraStatus]: () => UNAVAILABLE_CAMERA,
    [Command.SetAppPrefs]: () => null,
    [Command.UpdateOverview]: () => ({ currentVersion: '0.1.0', configured: false }),
    [Command.SetStudioMode]: () => null,
    [Command.CloseGuests]: () => null,
    [Command.ApplyBroadcast]: () => [],
    [Command.OAuthPlatforms]: () => [],
    [Command.UnreadableTransitions]: () => [],
    [Command.VideoEncoders]: () => ['x264', 'videoToolboxH264', 'videoToolboxHevc', 'proRes'],
    [Command.CommonFrameRates]: () => COMMON_FRAME_RATES,
    [Command.SourceSizes]: () => [],
    [Command.AvailableFilters]: () => [],
    [Command.Extensions]: () => [],
    [Command.ListAudioOutputs]: () => [{ id: 'airpods', name: 'AirPods Pro' }],
    [Command.ListDisplays]: () => [],
    [Command.ListApplications]: () => [{ name: 'Pages', bundleId: 'com.apple.iWork.Pages' }],
    [Command.StoppedCaptures]: () => [],
    [Command.CaptureAudioSources]: () => [],
    [Command.NvidiaAudioAvailable]: () => false,
    [Command.MediaStatuses]: () => [],
    [Command.BrowserAvailable]: () => true,
    [Command.ListFonts]: () => [],
    [Command.ListMonitors]: () => [],
    [Command.SetTileLabels]: () => null,
    [Command.MultiviewLayoutCells]: () => [],
    [Command.SystemStats]: () => systemStats(),
    [PluginCommand.ShortcutUnregisterAll]: () => null,
    [PluginCommand.ShortcutRegister]: () => null,
    [PluginCommand.EventListen]: () => 1,
    [PluginCommand.EventUnlisten]: () => null,
    ...handlers,
  };
  mockIPC((command, args) => {
    const payload = (args ?? {}) as Record<string, unknown>;
    calls.push({ command, args: payload });
    const handler = all[command];
    if (!handler) throw new Error(`unhandled command ${command}`);
    return handler(payload);
  });
  return { calls };
}
