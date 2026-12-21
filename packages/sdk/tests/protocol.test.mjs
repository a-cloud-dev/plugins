import { test } from 'node:test'
import assert from 'node:assert/strict'
import { build } from 'esbuild'

const output = await build({ entryPoints: ['packages/sdk/src/protocol.ts'], bundle: true, platform: 'node', format: 'esm', write: false })
const sdk = await import('data:text/javascript;base64,' + Buffer.from(output.outputFiles[0].text).toString('base64'))

test('accepts version 1 and ignores unknown capabilities', () => {
  assert.deepEqual(sdk.readEditorProtocol({ version: 1, capabilities: ['save', 'future'] }), { version: 1, capabilities: ['save'] })
  assert.equal(sdk.readEditorProtocol({ version: 2, capabilities: [] }), undefined)
  assert.equal(sdk.readEditorProtocol({ version: 1 }), undefined)
})

test('negotiates initialization and rejects unavailable RPC', async () => {
  const handlers = new Set()
  const sent = []
  const parent = { postMessage: message => sent.push(message) }
  globalThis.window = {
    parent,
    addEventListener: (_, fn) => handlers.add(fn),
    removeEventListener: (_, fn) => handlers.delete(fn),
    setTimeout,
  }
  const receive = data => handlers.forEach(handler => handler({ source: parent, data }))
  const messages = []
  const unsubscribe = sdk.subscribeHostMessages(message => messages.push(message))
  sdk.postReady()
  assert.deepEqual(sent[0].versions, [1])
  receive({ type: 'acloud:init', name: 'test', protocol: { version: 2, capabilities: [] } })
  assert.equal(messages[0].type, 'acloud:protocol-error')
  await assert.rejects(sdk.rpcCall('test'), /unavailable/)
  receive({ type: 'acloud:init', name: 'test', protocol: { version: 1, capabilities: ['save'] } })
  await assert.rejects(sdk.rpcCall('test'), /unavailable/)
  receive({ type: 'acloud:init', name: 'legacy' })
  assert.equal(messages.at(-1).name, 'legacy')
  unsubscribe()
  delete globalThis.window
})

test('correlates RPC responses and ignores messages from other windows', async () => {
  const handlers = new Set()
  let request
  const parent = { postMessage: message => { request = message } }
  globalThis.window = { parent, addEventListener: (_, fn) => handlers.add(fn), removeEventListener: (_, fn) => handlers.delete(fn), setTimeout: () => 0, clearTimeout: () => {} }
  const unsubscribe = sdk.subscribeHostMessages(() => {})
  const promise = sdk.rpcCall('lookup', { id: 1 })
  handlers.forEach(handler => handler({ source: {}, data: { type: 'acloud:rpc:result', id: request.id, ok: true, result: 'wrong' } }))
  handlers.forEach(handler => handler({ source: parent, data: { type: 'acloud:rpc:result', id: request.id, ok: true, result: { data: 'right' } } }))
  assert.equal(await promise, 'right')
  unsubscribe()
  delete globalThis.window
})
