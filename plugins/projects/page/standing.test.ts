import { expect, test } from 'vitest'
import { issue } from './samples.ts'
import { standing } from './standing.ts'

const row = (id: number) => ({ ...issue(id, 10, null), reporterId: null })
const [one, two, three, four] = [row(1), row(2), row(3), row(4)]
const keys = (rows: { id: number }[]) => rows.map(({ id }) => id)

test('kept issues stand where they stood, all others as the server sorts them', () => {
  const page = { issues: [four, one, three], total: 3 }
  expect(keys(standing([1, 2, 3, 4], [2], { page, staying: [two] }))).toEqual([4, 2, 1, 3])
  expect(keys(standing([1, 2, 3, 4], [1, 4], { page }))).toEqual([1, 3, 4])
  expect(keys(standing([], [2], { page, staying: [two] }))).toEqual([4, 1, 3, 2])
})
