import { invoke } from '@tauri-apps/api/core';
import type { Command } from './Command';
import type { CommandMap } from './CommandMap';

export function call<C extends Command>(
  command: C,
  args: CommandMap[C]['args'],
): Promise<CommandMap[C]['result']> {
  return invoke<CommandMap[C]['result']>(command, args);
}
