import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test } from 'vitest';

const BINDINGS = resolve(__dirname, '../../../src/shared/bindings');
const SECRET_FIELD = /\b(password|secret|token|streamKey|apiKey)\??:\s*string\b/i;
const RESULT = /^\s*\w+: \{ args: \w+; result: (.+) \};$/gm;
const TYPE_NAME = /\b[A-Z]\w*\b/g;
const IMPORT = /import type \{ (\w+) \}/g;

const source = (type: string) => readFileSync(resolve(BINDINGS, `${type}.ts`), 'utf8');

function reachableFromResults(): Map<string, string> {
  const map = source('OperationMap');
  const pending = [...map.matchAll(RESULT)].flatMap(
    ([, result = '']) => result.match(TYPE_NAME) ?? [],
  );
  const seen = new Map<string, string>();
  for (let type = pending.pop(); type !== undefined; type = pending.pop()) {
    if (seen.has(type) || type === 'Array' || type === 'Record') continue;
    const text = source(type);
    seen.set(type, text);
    pending.push(...[...text.matchAll(IMPORT)].flatMap(([, name]) => name ?? []));
  }
  return seen;
}

test('no operation result carries a secret in clear', () => {
  const types = reachableFromResults();
  expect(types.has('Setup')).toBe(true);
  const leaking = [...types].filter(([, text]) => SECRET_FIELD.test(text)).map(([type]) => type);
  expect(leaking).toEqual([]);
});

test('the remote pairing QR, which embeds the password, stays out of the catalog', () => {
  expect(reachableFromResults().has('Connection')).toBe(false);
});
