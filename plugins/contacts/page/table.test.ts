import { expect, test } from 'vitest'
import { COLUMNS, columnsOf, lineOf } from './parts/table.ts'
import type { Row } from './shared/types.ts'

const t = (key: string) => key
const row: Row = { id: 1, name: 'Ida Lund', company: '', job: '', email: 'ida@example.com', phone: '', city: '', labels: ['Choir', 'Work'], starred: false, book: 'b1', birthday: '', photo: false }
const LEAST = { wide: 256, fixed: 144 }
const ROOM_AT_1440 = 1014

test('labels stand behind the name, where no width can hide them', () => {
  expect(columnsOf(t, ['email', 'labels']).map((column) => column.key)).toEqual(['name', 'email'])
  const { cells } = lineOf(t, row, ['email', 'labels'], false)
  expect(cells).toHaveLength(2)
  expect(cells[0]).toEqual([expect.objectContaining({ kind: 'avatar' }), { kind: 'text', text: 'Ida Lund' }, { kind: 'tag', label: 'Choir' }, { kind: 'tag', label: 'Work' }])
  expect(lineOf(t, row, ['email'], false).cells[0]).toHaveLength(2)
})

test.each([[['email', 'phone', 'company', 'labels']], [COLUMNS]])('every ticked column has room on a wide window: %s', (chosen) => {
  const least = columnsOf(t, chosen).reduce((sum, column) => sum + (column.grow ? LEAST.wide : LEAST.fixed), 0)
  expect(least).toBeLessThanOrEqual(ROOM_AT_1440)
})
