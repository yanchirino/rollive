import { invoke } from '@tauri-apps/api/core';
import type { Operation, OperationMap } from '../bindings/OperationMap';

export const INVOKE_OPERATION = 'invoke_operation';

export function operate<O extends Operation>(
  name: O,
  args: OperationMap[O]['args'],
): Promise<OperationMap[O]['result']> {
  return invoke<OperationMap[O]['result']>(INVOKE_OPERATION, { name, args });
}
