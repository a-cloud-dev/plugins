import { describe, expect, test } from 'vitest'
import { de, en, type MessageKey } from '@/i18n/messages'
import { menuTabs, paletteGroups, tabEntries, type Runner } from '@/ui/editor/model/commandModel'
import type { EngineSession } from '@/ui/editor/engine/session'
import { openCorpus, wasmBuilt } from '@/ui/editor/testing/realEngine'
import { documentAdapter } from './adapters/document'
import { labelsFor } from './labels'

const isKey = (key: string): key is MessageKey => key in en

describe.skipIf(!wasmBuilt)('editor labels in english and german', () => {
  test('every command the menus and the palette can show has an english and a german label', async () => {
    const session = await openCorpus()
    const shown = session.commands().filter((command) => documentAdapter.tabs.includes(command.location.split('›')[0]?.trim() ?? ''))
    expect(shown.map((command) => `editor.cmd.${command.id}`).filter((key) => !isKey(key))).toEqual([])
    const german = labelsFor('de')
    const english = labelsFor('en')
    for (const command of shown) {
      expect(english.command(command.id, '?'), command.id).toBe(command.label)
      expect(german.command(command.id, '?'), command.id).not.toBe('?')
      const key = `editor.cmd.${command.id}`
      expect(isKey(key) ? de[key] : '', command.id).toBeTruthy()
    }
  })

  test('plurals, page indicator and tabs follow the locale', () => {
    const german = labelsFor('de')
    expect(german.command('format.bold', '?')).toBe('Fett')
    expect(german.tab('Home')).toBe('Start')
    expect(german.words(1)).toBe('1 Wort')
    expect(german.words(63)).toBe('63 Wörter')
    expect(german.pageOf(2, 5)).toBe('Seite 2 von 5')
    expect(labelsFor('en').words(1)).toBe('1 word')
    expect(labelsFor('en').words(2)).toBe('2 words')
  })

  test('the german menu and palette show german names', async () => {
    const session: EngineSession = await openCorpus()
    const runner: Runner = { run: () => undefined, readOnly: false, format: {}, adapter: documentAdapter, openPanel: () => undefined, labels: labelsFor('de'), collab: false }
    const home = menuTabs(session.commands(), documentAdapter)[0]
    if (!home) throw new Error('no home tab')
    expect(tabEntries(home, runner, false).some((entry) => entry.kind !== 'separator' && entry.kind !== 'heading' && entry.kind !== 'node' && entry.label === 'Schrift')).toBe(true)
    const groups = paletteGroups(session.commands(), 'fett', runner, false)
    expect(groups[0]?.heading).toBe('Start')
    expect(groups[0]?.items[0]?.label).toBe('Fett')
  })
})
