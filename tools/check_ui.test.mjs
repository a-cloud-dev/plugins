import test from 'node:test'
import assert from 'node:assert/strict'
import { violations } from './check_ui.mjs'

test('blocks local control substitutes inside plugin code', () => {
  for (const snippet of ['<button />', '<div onClick={go} />', '<span role="menu" />', '<input />', 'document.createElement("select")', 'import { Button } from "some-ui"']) {
    assert.ok(violations(snippet).length, snippet)
  }
})

test('permits the shared UI and rendering surfaces', () => {
  assert.deepEqual(violations('import { RowButton } from "@acloud/plugin-sdk"; const app = <section><RowButton onClick={go} /><canvas /></section>'), [])
})
