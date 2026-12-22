import { describe, expect, test } from 'vitest'
import { de, en, type MessageKey } from '@/i18n/messages'
import { menuTabs } from '@/ui/editor/model/commandModel'
import { pdfAdapter } from './adapters/pdf'
import { openPdf, pdfWasmBuilt } from './adapters/pdf/realPdf'
import { labelsFor } from './labels'

describe.skipIf(!pdfWasmBuilt)('pdf command labels in english and german', () => {
  test('every command id has an english and a german label, and the tabs and groups are german', async () => {
    const session = await openPdf()
    const isKey = (key: string): key is MessageKey => key in en
    const ids = session.commands().map((command) => command.id)
    expect(ids.map((id) => `editor.cmd.${id}`).filter((key) => !isKey(key))).toEqual([])
    const german = labelsFor('de')
    const english = labelsFor('en')
    for (const id of ids) {
      expect(english.command(id, '?'), id).not.toBe('?')
      expect(german.command(id, '?'), id).not.toBe('?')
      const key = `editor.cmd.${id}`
      expect(isKey(key) ? de[key] : '', id).toBeTruthy()
    }
    const tabs = menuTabs(session.commands(), pdfAdapter)
    expect(tabs.map((tab) => german.tab(tab.name))).toEqual(['Start', 'Kommentieren', 'Formulare', 'Seiten', 'Schwärzen'])
    for (const group of tabs.flatMap((tab) => tab.groups.map((entry) => entry.name))) expect(german.group(group), group).not.toBe(group.replace(/./, (c) => c))
    expect(german.group('Redaction')).toBe('Schwärzung')
  })
})
