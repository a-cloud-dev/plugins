import { expect, test } from 'vitest'
import { Keymap, type Pressed } from './keys.ts'

const command = (id: string, shortcut: string) => ({ id, label: id, location: '', shortcut, changes: true })
const press = (key: string, held: Partial<Pressed> = {}): Pressed => ({ key, code: '', ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...held })

const keys = new Keymap([command('bold', 'Mod+B'), command('end', 'End / Mod+Right'), command('up', 'Up'), command('heading', 'Mod+Alt+1')])

test('a shortcut finds its command, also as an alternative', () => {
  expect(keys.find(press('b', { ctrlKey: true }), false)).toEqual({ id: 'bold', params: {} })
  expect(keys.find(press('ArrowRight', { ctrlKey: true }), false)?.id).toBe('end')
  expect(keys.find(press('¡', { metaKey: true, altKey: true, code: 'Digit1' }), true)?.id).toBe('heading')
})

test('shift with a move selects', () => {
  expect(keys.find(press('ArrowUp', { shiftKey: true }), false)).toEqual({ id: 'up', params: { extend: true } })
  expect(keys.find(press('ArrowRight', { metaKey: true, shiftKey: true }), true)).toEqual({ id: 'end', params: { extend: true } })
})

test('plain letters are typed', () => {
  expect(keys.find(press('b'), false)).toBeNull()
})
