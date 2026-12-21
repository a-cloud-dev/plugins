import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { transform } from 'esbuild'

const bridgePath = process.env.ACLOUD_HOST_BRIDGE

test('host negotiates supported versions and legacy clients', { skip: !bridgePath }, async () => {
  const bridge = await readFile(bridgePath, 'utf8')
  const start = bridge.indexOf('const editorCapabilities =')
  const end = bridge.indexOf('function parseIncoming(')
  assert.ok(start >= 0 && end > start)
  const { code } = await transform(bridge.slice(start, end), { loader: 'ts', format: 'esm' })
  const { negotiateEditorProtocol } = await import('data:text/javascript;base64,' + Buffer.from(code).toString('base64'))
  assert.equal(negotiateEditorProtocol(undefined, undefined), 'legacy')
  assert.equal(negotiateEditorProtocol([2], ['save']), null)
  assert.equal(negotiateEditorProtocol([1], undefined), null)
  assert.deepEqual(negotiateEditorProtocol([2, 1], ['save', 'future']), { version: 1, capabilities: ['save'] })
})
