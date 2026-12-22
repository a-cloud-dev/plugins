import { describe, expect, test } from 'vitest'
import { bindCommands } from './bind'
import { findByShortcut, formatShortcut, matchesShortcut } from './shortcuts'

const press = (key: string, extra: Partial<{ ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; altKey: boolean }> = {}) => ({
  key,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  altKey: false,
  ...extra,
})

describe('shortcuts', () => {
  test('mod matches ctrl and meta', () => {
    expect(matchesShortcut(press('b', { ctrlKey: true }), { key: 'b', mod: true })).toBe(true)
    expect(matchesShortcut(press('b', { metaKey: true }), { key: 'b', mod: true })).toBe(true)
  })

  test('extra modifiers do not match', () => {
    expect(matchesShortcut(press('b', { ctrlKey: true, shiftKey: true }), { key: 'b', mod: true })).toBe(false)
    expect(matchesShortcut(press('b'), { key: 'b', mod: true })).toBe(false)
  })

  test('formats per platform', () => {
    const shortcut = { key: 'z', mod: true, shift: true }
    expect(formatShortcut(shortcut, { apple: true, ctrl: 'Ctrl', shift: 'Shift' })).toBe('⇧⌘Z')
    expect(formatShortcut(shortcut, { apple: false, ctrl: 'Strg', shift: 'Umschalt' })).toBe('Strg+Umschalt+Z')
  })

  test('finds a bound command through its alternative shortcut', () => {
    const commands = bindCommands(
      [{ id: 'redo', label: 'office.cmd.redo', shortcut: { key: 'z', mod: true, shift: true }, alsoWith: [{ key: 'y', mod: true }] }],
      { redo: () => undefined },
    )
    expect(findByShortcut(commands.values(), press('y', { ctrlKey: true }))?.id).toBe('redo')
  })

  test('commands without a handler are disabled', () => {
    const commands = bindCommands([{ id: 'x', label: 'office.cmd.redo' }], {})
    expect(commands.get('x')?.enabled).toBe(false)
  })
})
