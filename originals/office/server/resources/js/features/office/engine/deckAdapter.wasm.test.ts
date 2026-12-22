import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, test } from 'vitest'
import { de, en, type MessageKey } from '@/i18n/messages'
import type { EngineSession } from '@/ui/editor/engine/session'
import { entryFor, menuTabs, paletteGroups, type Runner } from '@/ui/editor/model/commandModel'
import { presentationAdapter } from './adapters/presentation'
import { openKind, windowOf } from './adapters/realKind'
import { deckWasmBuilt, openDeck } from './adapters/presentation/realDeck'
import { labelsFor } from './labels'

describe.skipIf(!deckWasmBuilt)('the presentation adapter on the real deckcraft engine', () => {
  let session: EngineSession
  const runner = (readOnly: boolean): Runner => ({ run: () => undefined, readOnly, format: {}, adapter: presentationAdapter, openPanel: () => undefined, labels: labelsFor('en'), collab: false })
  beforeAll(async () => {
    session = await openDeck()
  })

  test('the menus come from the engine and the toolbar commands exist', () => {
    const tabs = menuTabs(session.commands(), presentationAdapter).map((tab) => tab.name)
    expect(tabs.slice(0, 3)).toEqual(['Home', 'Insert', 'Design'])
    const ids = new Set(session.commands().map((command) => command.id))
    for (const tool of presentationAdapter.quick) expect(ids.has(tool.id), tool.id).toBe(true)
    for (const id of presentationAdapter.context) expect(ids.has(id), id).toBe(true)
  })

  test('a shape text set with the id from the view lands in the deck and undo takes it back', async () => {
    type Shapes = { shapes: { id: string; text: string }[] }
    const target = (await windowOf<Shapes>(session, {})).shapes.find((shape) => shape.text !== '')
    if (!target) throw new Error('no text shape')
    await session.run('text.set', { id: target.id, text: 'Neuer Titel' })
    expect((await windowOf<Shapes>(session, {})).shapes.find((shape) => shape.id === target.id)?.text).toBe('Neuer Titel')
    await session.undo()
    expect((await windowOf<Shapes>(session, {})).shapes.find((shape) => shape.id === target.id)?.text).toBe(target.text)
  })

  test('going to a slide moves the current slide in the cached window', async () => {
    const current = () => {
      const cached = session.lastWindow({})
      return typeof cached === 'object' && cached !== null && 'current' in cached ? cached.current : -1
    }
    await windowOf<{ current: number }>(session, {})
    await session.run('slide.new', {})
    await session.settled()
    expect(current()).toBe(1)
    await session.run('slide.go', { index: 0 })
    await session.settled()
    expect(current()).toBe(0)
  })

  test('read only blocks commands that change the deck and keeps the others', () => {
    const commands = session.commands()
    const duplicate = commands.find((c) => c.id === 'edit.duplicate')
    const copy = commands.find((c) => c.id === 'edit.copy')
    if (!duplicate || !copy) throw new Error('missing commands')
    expect(entryFor(duplicate, runner(true), false)).toMatchObject({ disabled: true })
    expect(entryFor(copy, runner(true), false)).toMatchObject({ disabled: false })
  })

  test('the palette finds a command by its label', () => {
    const groups = paletteGroups(session.commands(), 'new slide', runner(false), false)
    expect(groups.flatMap((group) => group.items).some((item) => item.id === 'slide.new')).toBe(true)
  })

  test('every command the menus and the palette show has an english and a german label', () => {
    const isKey = (key: string): key is MessageKey => key in en
    const shown = menuTabs(session.commands(), presentationAdapter).flatMap((tab) => tab.groups.flatMap((group) => group.commands))
    expect(shown.map((command) => `editor.cmd.${command.id}`).filter((key) => !isKey(key))).toEqual([])
    const german = labelsFor('de')
    for (const command of shown) {
      expect(german.command(command.id, '?'), command.id).not.toBe('?')
      const key = `editor.cmd.${command.id}`
      expect(isKey(key) ? de[key] : '', command.id).toBeTruthy()
    }
    expect(german.tab('Transitions')).toBe('Übergänge')
  })

  test('the view lists the slides, the shapes with resolved boxes and renders a slide to pixels', async () => {
    const view = await windowOf<{ slides: unknown[]; pages: unknown[]; slideSize: { w: number; h: number } }>(session, {})
    expect(view.slides.length).toBeGreaterThan(0)
    expect(view.pages.length).toBe(view.slides.length)
    const tile = await session.tile({ page: 0, x: 0, y: 0, w: view.slideSize.w, h: view.slideSize.h, scale: 0.25 })
    expect(tile.width).toBe(Math.round(view.slideSize.w * 0.25))
    expect(tile.rgba.length).toBe(tile.width * tile.height * 4)
  })

  test('adding a slide, editing the notes and undoing go through the session', async () => {
    const count = async () => (await windowOf<{ slides: unknown[] }>(session, {})).slides.length
    const before = await count()
    await session.run('slide.new', {})
    expect(await count()).toBe(before + 1)
    await session.run('slide.notes', { text: 'spoken' })
    expect((await windowOf<{ notes: string }>(session, {})).notes).toBe('spoken')
    await session.undo()
    await session.undo()
    expect(await count()).toBe(before)
    expect((await session.save('pptx')).byteLength).toBeGreaterThan(1000)
  })
})

test.skipIf(!deckWasmBuilt)('editing a gallery presentation preserves its master and layouts', async () => {
  const name = 'pitch-de.pptx'
  const source = readFileSync(`resources/templates/${name}`)
  const deck = await openKind('presentation', name, source)
  type Shapes = { shapes: { id: string; text: string }[] }
  const title = (await windowOf<Shapes>(deck, {})).shapes.find((shape) => shape.text.includes('Ideen'))
  if (!title) throw new Error('missing title')
  await deck.run('text.set', { id: title.id, text: 'Projektstart' })
  const saved = await deck.save('pptx')
  const reopened = await openKind('presentation', name, saved)
  expect((await windowOf<Shapes>(reopened, {})).shapes.some((shape) => shape.text === 'Projektstart')).toBe(true)
  const archive = Buffer.from(saved)
  expect(archive.includes('ppt/slideMasters/slideMaster1.xml')).toBe(true)
  for (let index = 1; index <= 5; index++) expect(archive.includes(`ppt/slideLayouts/slideLayout${index}.xml`)).toBe(true)
})
