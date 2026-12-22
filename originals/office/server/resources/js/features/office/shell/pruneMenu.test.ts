import { describe, expect, test } from 'vitest'
import { bindCommands } from '../commands/bind'
import { cmd, SEP, sub } from './menuNodes'
import { pruneMenus } from './pruneMenu'

const defs = [
  { id: 'a', label: 'office.cmd.undo' as const },
  { id: 'b', label: 'office.cmd.redo' as const },
  { id: 'c', label: 'office.cmd.cut' as const },
]

describe('pruneMenus', () => {
  test('hides what has no handler and tidies separators and empty submenus', () => {
    const commands = bindCommands(defs, { a: () => undefined, c: () => undefined })
    const menus = pruneMenus(
      [
        { id: 'one', label: 'office.menu.file', entries: [cmd('b'), SEP, cmd('a'), SEP, sub('office.cmd.text', cmd('b')), cmd('c'), SEP] },
        { id: 'two', label: 'office.menu.edit', entries: [cmd('b')] },
      ],
      commands,
    )
    expect(menus.map((menu) => menu.id)).toEqual(['one'])
    expect(menus[0]?.entries).toEqual([cmd('a'), SEP, cmd('c')])
  })

  test('keeps commands that are only disabled by state', () => {
    const commands = bindCommands(defs, { a: () => undefined }, { disabled: new Set(['a']) })
    const menus = pruneMenus([{ id: 'one', label: 'office.menu.file', entries: [cmd('a')] }], commands)
    expect(menus).toHaveLength(1)
    expect(commands.get('a')?.enabled).toBe(false)
  })
})
