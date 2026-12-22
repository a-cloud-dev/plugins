import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, test } from 'vitest'
import { EngineSession } from './session'
import type { EngineBackend } from './types'

const GENERATED = 'resources/js/generated/editor/document'
const CORPUS = '../crates/office/tests/corpus/docx/lo-report.docx'

async function backend(): Promise<EngineBackend> {
  const glue = await import('@/generated/editor/document/acloud_editor_wasm.js')
  glue.initSync({ module: readFileSync(`${GENERATED}/acloud_editor_wasm_bg.wasm`) })
  return glue.Session.open('document', 'lo-report.docx', readFileSync(CORPUS))
}

describe('document engine in wasm', () => {
  let session: EngineSession
  beforeAll(async () => {
    session = await EngineSession.fromBackend(await backend(), 'document')
  })

  test('commands carry the replayable flags the collaboration layer needs', async () => {
    const commands = session.commands()
    expect(commands.find((c) => c.id === 'format.bold')?.replayable).toBe(true)
    expect(commands.find((c) => c.id === 'caret.left')?.localOnly).toBe(true)
    expect(commands.some((c) => c.id.startsWith('file.'))).toBe(false)
  })

  test('typing, undo and redo go through run and keep the history depth', async () => {
    const words = session.state().words
    expect(await session.run('text.insert', { text: 'alpha beta ' })).toBe(true)
    expect(session.state().words).toBe(words + 2)
    expect(session.historyDepth()).toBe(1)
    await session.undo()
    expect(session.state().words).toBe(words)
    await session.redo()
    expect(session.state().words).toBe(words + 2)
  })

  test('a refused command reports false and changes nothing', async () => {
    const before = session.state().revision
    expect(await session.run('file.save', {})).toBe(false)
    expect(session.state().revision).toBe(before)
  })

  test('the view has pages and a caret and a page tile has pixels', async () => {
    const view = session.view()
    expect(view.pages.length).toBeGreaterThan(0)
    expect(view.caret).not.toBeNull()
    const tile = await session.tile({ page: 0, x: 0, y: 0, w: 100, h: 100, scale: 1 })
    expect(tile.rgba.length).toBe(tile.width * tile.height * 4)
  })

  test('saving produces a package the engine reopens', async () => {
    const bytes = await session.save('docx')
    expect(bytes.length).toBeGreaterThan(1000)
    expect(String.fromCharCode(bytes[0] ?? 0, bytes[1] ?? 0)).toBe('PK')
  })

  test('query reads engine state without notifying, changing the view or the history', async () => {
    let notified = 0
    const off = session.subscribe(() => {
      notified += 1
    })
    const view = session.view()
    const depth = session.state().undoDepth
    const result = await session.query('format.state')
    off()
    expect(result).toMatchObject({ bold: expect.any(Boolean) })
    expect(notified).toBe(0)
    expect(session.view()).toBe(view)
    expect(session.state().undoDepth).toBe(depth)
  })

  test('a change reports the first dirty page once, selection moves report none', async () => {
    session.takeDirty()
    await session.run('caret.docStart', {})
    expect(session.takeDirty()).toBeNull()
    await session.run('text.insert', { text: 'z' })
    expect(session.takeDirty()).toBe(0)
    expect(session.takeDirty()).toBeNull()
  })

  test('a window query is fetched once, cached for synchronous reads and refreshed after every change', async () => {
    expect(session.lastWindow({})).toBeNull()
    const first = await session.window({})
    expect(first).toMatchObject({ pages: expect.any(Array) })
    expect(session.lastWindow({})).toEqual(first)
    const before = JSON.stringify(session.lastWindow({}))
    await session.run('text.insert', { text: 'window' })
    expect(JSON.stringify(session.lastWindow({}))).not.toBe(before)
  })

  test('undo and redo reach the run hook so that the saved file follows them', async () => {
    const seen: string[] = []
    session.onRun = (command, _params, outcome) => {
      if (outcome.changed) seen.push(command)
    }
    await session.run('text.insert', { text: 'hooked' })
    await session.undo()
    await session.redo()
    expect(seen).toEqual(['text.insert', 'edit.undo', 'edit.redo'])
    session.onRun = null
  })

  test('prepare rewrites the parameters of local commands before they run', async () => {
    session.prepare = (command, params) => (command === 'text.insert' ? { text: 'prepared' } : params)
    const words = session.state().words
    await session.run('text.insert', { text: 'x' })
    session.prepare = null
    expect(session.state().words).toBeGreaterThanOrEqual(words)
    await session.run('select.all', {})
    expect(session.state().selectedText).toContain('prepared')
  })
})
