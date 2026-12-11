import {
  ArrowLeftRight,
  Bookmark,
  CircleDot,
  CircleStop,
  Columns2,
  Eye,
  EyeOff,
  Headphones,
  History,
  LayoutGrid,
  MessageSquareX,
  MicOff,
  Monitor,
  MonitorOff,
  Pause,
  Play,
  Radio,
  RotateCcw,
  Scissors,
  SkipBack,
  SkipForward,
  Square,
  Video,
  VideoOff,
  Volume2,
  VolumeX,
  Zap,
} from '@lucide/svelte';
import type { LucideIcon } from '@lucide/svelte';
import type { FrontendAction } from '$src/shared/bindings/FrontendAction';
import type { HotkeyTarget } from '$src/shared/bindings/HotkeyTarget';
import type { ItemHotkey } from '$src/shared/bindings/ItemHotkey';
import type { SourceHotkey } from '$src/shared/bindings/SourceHotkey';
import type { MessageKey } from '$src/shared/i18n/types';
import { HotkeyGroup } from './HotkeyGroup';
import { HotkeyScope } from './HotkeyScope';

export interface HotkeyInfo {
  label: MessageKey;
  icon: LucideIcon;
  group: HotkeyGroup;
  scope: HotkeyScope;
}

const info = (
  label: MessageKey,
  icon: LucideIcon,
  group: HotkeyGroup,
  scope: HotkeyScope = HotkeyScope.Global,
): HotkeyInfo => ({ label, icon, group, scope });

const { Output, Scenes, Audio, Sources, Chat } = HotkeyGroup;
const { App } = HotkeyScope;

export const FRONTEND_HOTKEYS: Record<FrontendAction, HotkeyInfo> = {
  startStreaming: info('hotkeys.startStreaming', Radio, Output),
  stopStreaming: info('hotkeys.stopStreaming', Radio, Output),
  forceStopStreaming: info('hotkeys.forceStopStreaming', CircleStop, Output),
  startRecording: info('hotkeys.startRecording', CircleDot, Output),
  stopRecording: info('hotkeys.stopRecording', CircleDot, Output),
  pauseRecording: info('hotkeys.pauseRecording', Pause, Output),
  unpauseRecording: info('hotkeys.unpauseRecording', Play, Output),
  splitFile: info('hotkeys.splitFile', Scissors, Output),
  addChapterMarker: info('hotkeys.addChapterMarker', Bookmark, Output, App),
  startReplayBuffer: info('hotkeys.startReplayBuffer', History, Output),
  stopReplayBuffer: info('hotkeys.stopReplayBuffer', History, Output),
  saveReplay: info('hotkeys.saveReplay', History, Output),
  startVirtualCamera: info('hotkeys.startVirtualCamera', Video, Output),
  stopVirtualCamera: info('hotkeys.stopVirtualCamera', VideoOff, Output),
  enablePreview: info('hotkeys.enablePreview', Monitor, Scenes, App),
  disablePreview: info('hotkeys.disablePreview', MonitorOff, Scenes, App),
  enableStudioMode: info('hotkeys.enableStudioMode', Columns2, Scenes),
  disableStudioMode: info('hotkeys.disableStudioMode', Columns2, Scenes),
  transition: info('hotkeys.transition', ArrowLeftRight, Scenes, App),
  clearFeatured: info('hotkeys.clearFeatured', MessageSquareX, Chat),
  skipFeatured: info('hotkeys.skipFeatured', SkipForward, Chat),
};

export const SOURCE_HOTKEY_INFO: Record<SourceHotkey, HotkeyInfo> = {
  mute: info('hotkeys.mute', VolumeX, Audio),
  unmute: info('hotkeys.unmute', Volume2, Audio),
  pushToMute: info('hotkeys.pushToMute', MicOff, Audio),
  pushToTalk: info('hotkeys.pushToTalk', Headphones, Audio),
  mediaPlay: info('hotkeys.mediaPlay', Play, Sources),
  mediaPause: info('hotkeys.mediaPause', Pause, Sources),
  mediaPlayPause: info('hotkeys.mediaPlayPause', Play, Sources),
  mediaRestart: info('hotkeys.mediaRestart', RotateCcw, Sources),
  mediaStop: info('hotkeys.mediaStop', Square, Sources),
  slideNext: info('hotkeys.slideNext', SkipForward, Sources),
  slidePrevious: info('hotkeys.slidePrevious', SkipBack, Sources),
};

export const ITEM_HOTKEY_INFO: Record<ItemHotkey, HotkeyInfo> = {
  show: info('hotkeys.show', Eye, Sources, App),
  hide: info('hotkeys.hide', EyeOff, Sources, App),
};

const SCENE_HOTKEY = info('hotkeys.selectScene', LayoutGrid, Scenes, App);
const QUICK_HOTKEY = info('hotkeys.quickTransition', Zap, Scenes, App);

/** How a hotkey is named, drawn, grouped and where it listens. */
export function hotkeyInfo(target: HotkeyTarget): HotkeyInfo {
  switch (target.type) {
    case 'frontend':
      return FRONTEND_HOTKEYS[target.action];
    case 'source':
      return SOURCE_HOTKEY_INFO[target.action];
    case 'item':
      return ITEM_HOTKEY_INFO[target.action];
    case 'scene':
      return SCENE_HOTKEY;
    case 'quickTransition':
      return QUICK_HOTKEY;
  }
}
