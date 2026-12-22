import { describe, expect, test } from 'vitest'
import { buildMenu, normalizeShortcut, shortcutIndex } from './commands'
import type { CommandDescriptor } from './types'

function command(id: string, location: string, shortcut = ''): CommandDescriptor {
  return { id, label: id, location, shortcut, params: '{}', enabled: true, disabledReason: null, replayable: true, localOnly: false }
}

describe('engine commands', () => {
  const commands = [command('format.bold', 'Home › Font', 'Mod+B'), command('para.alignLeft', 'Home › Paragraph'), command('insert.table', 'Insert › Tables'), command('caret.left', 'Navigation', 'Left')]

  test('menus are generated from the registry locations', () => {
    const tabs = buildMenu(commands, ['Home', 'Insert', 'Review'])
    expect(tabs.map((tab) => tab.name)).toEqual(['Home', 'Insert'])
    expect(tabs[0]?.groups.map((group) => group.name)).toEqual(['Font', 'Paragraph'])
    expect(tabs[0]?.groups[0]?.commands.map((entry) => entry.id)).toEqual(['format.bold'])
  })

  test('keyboard events map to the registry notation', () => {
    const plain = { ctrlKey: false, metaKey: false, shiftKey: false, altKey: false }
    expect(normalizeShortcut({ ...plain, key: 'b', ctrlKey: true })).toBe('Mod+B')
    expect(normalizeShortcut({ ...plain, key: 'b', metaKey: true })).toBe('Mod+B')
    expect(normalizeShortcut({ ...plain, key: 'ArrowLeft' })).toBe('Left')
    expect(normalizeShortcut({ ...plain, key: 'ArrowLeft', shiftKey: true })).toBe('Shift+Left')
    expect(shortcutIndex(commands).get('Mod+B')).toBe('format.bold')
    expect(shortcutIndex(commands).get('Left')).toBe('caret.left')
  })
})
