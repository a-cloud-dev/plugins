import { Bold, Table } from 'lucide-react'
import { expect, test } from 'vitest'
import { commandsOf, search, tips } from './found.ts'
import { button, menu, type Tab } from './ribbon.ts'

const TABS: Tab[] = [
  {
    key: 'home',
    words: ['Home', 'Start'],
    groups: [
      { key: 'font', words: ['Font', 'Schriftart'], icon: Bold, blocks: [{ rows: [[button('format.bold', ['Bold', 'Fett'], Bold)]] }] },
      { key: 'tables', words: ['Tables', 'Tabellen'], icon: Table, blocks: [{ big: menu('', ['Table', 'Tabelle'], Table, [{ id: 'table.deleteRow', words: ['Delete row', 'Zeile löschen'] }]) }] },
    ],
  },
]

test('a command is found by its own words, its accents left out and the words of the other language', () => {
  const commands = commandsOf(TABS)
  const ids = (wanted: string, german: boolean) => search(commands, wanted, german).map(({ action }) => action.id)

  expect(commands).toHaveLength(2)
  expect(ids('fe', true)).toEqual(['format.bold'])
  expect(ids('zeile loschen', true)).toEqual(['table.deleteRow'])
  expect(ids('bold', true)).toEqual(['format.bold'])
  expect(ids('nothing', false)).toEqual([])
})

test('key tips never repeat and never begin another one', () => {
  const few = tips(['Start', 'Seite', 'Ansicht', 'Aa', 'A'])
  const many = tips(Array.from({ length: 60 }, (_, index) => `Start ${index % 7}`))

  expect(new Set(few).size).toBe(5)
  expect(new Set(many).size).toBe(60)
  expect(many.every((tip) => tip.length === 2)).toBe(true)
})
