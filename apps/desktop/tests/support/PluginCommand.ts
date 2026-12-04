/** IPC commands the Tauri plugins register; tests answer them like app commands. */
export enum PluginCommand {
  EventListen = 'plugin:event|listen',
  EventUnlisten = 'plugin:event|unlisten',
  ShortcutRegister = 'plugin:global-shortcut|register',
  ShortcutUnregisterAll = 'plugin:global-shortcut|unregister_all',
  DialogOpen = 'plugin:dialog|open',
  DialogSave = 'plugin:dialog|save',
  DialogMessage = 'plugin:dialog|message',
  OpenUrl = 'plugin:opener|open_url',
  RevealItemInDir = 'plugin:opener|reveal_item_in_dir',
  SetFullscreen = 'plugin:window|set_fullscreen',
}
