import { describe, expect, test } from 'vitest'
import { bindCommands } from '../commands/bind'
import { DOCS_COMMANDS, SHARED_COMMANDS } from '../commands/definitions'
import { shortcutGroups } from './ShortcutsDialog'

const style = { apple: false, ctrl: 'Ctrl', shift: 'Shift' }
const all = [...SHARED_COMMANDS, ...DOCS_COMMANDS]

describe('shortcutGroups', () => {
  test('lists only commands with a handler and a shortcut, split into general and editor groups', () => {
    const commands = bindCommands(all, { bold: () => undefined, print: () => undefined, styleH1: () => undefined, pageSetup: () => undefined })
    const groups = shortcutGroups(commands, 'docs', style)
    expect(groups.map((group) => group.id)).toEqual(['general', 'docs'])
    expect(groups[0]?.rows.map((row) => row.id)).toEqual(['print', 'bold'])
    expect(groups[1]?.rows.map((row) => row.id)).toEqual(['styleH1'])
    expect(groups[0]?.rows[0]?.keys).toEqual(['Ctrl+P'])
  })

  test('shows every key combination of a command', () => {
    const commands = bindCommands(all, { redo: () => undefined })
    expect(shortcutGroups(commands, 'docs', style)[0]?.rows[0]?.keys).toEqual(['Ctrl+Y', 'Ctrl+Shift+Z'])
  })

  test('has no groups without handlers', () => {
    expect(shortcutGroups(bindCommands(all, {}), 'sheets', style)).toEqual([])
  })
})
