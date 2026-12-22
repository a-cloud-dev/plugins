import { describe, expect, test } from 'vitest'
import { de, en, type MessageKey } from '@/i18n/messages'
import { menuTabs } from '@/ui/editor/model/commandModel'
import { spreadsheetAdapter } from './adapters/spreadsheet'
import { openSheet, sheetWasmBuilt } from './adapters/spreadsheet/realSheet'
import { labelsFor } from './labels'

describe.skipIf(!sheetWasmBuilt)('spreadsheet command labels in english and german', () => {
  test('every command the menus and the palette show has an english and a german label', async () => {
    const session = await openSheet()
    const isKey = (key: string): key is MessageKey => key in en
    const shown = menuTabs(session.commands(), spreadsheetAdapter).flatMap((tab) => tab.groups.flatMap((group) => group.commands))
    expect(shown.map((command) => `editor.cmd.${command.id}`).filter((key) => !isKey(key))).toEqual([])
    const german = labelsFor('de')
    const english = labelsFor('en')
    for (const command of shown) {
      expect(english.command(command.id, '?'), command.id).not.toBe('?')
      expect(german.command(command.id, '?'), command.id).not.toBe('?')
      const key = `editor.cmd.${command.id}`
      expect(isKey(key) ? de[key] : '', command.id).toBeTruthy()
    }
    expect(german.tab('Formulas')).toBe('Formeln')
    expect(german.group('Function Library')).toBe('Funktionsbibliothek')
  })
})
