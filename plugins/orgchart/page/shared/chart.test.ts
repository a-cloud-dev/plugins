import { expect, test } from 'vitest'
import { layout, CARD } from '../../surface/tree/layout.ts'
import { above, chartOf, departmentsOf, isBelow, joined, preorder, search } from './chart.ts'
import { company, columnsOf } from './made-up.ts'

const small = () => chartOf(columnsOf([['Mara', 'Director', 'Top', -1], ['Jonas', 'Head', 'Works', 0], ['Elif', 'Head', 'Sales', 0], ['Omar', 'Shift', 'Works', 1], ['', 'Toolmaker', 'Works', 1]]))

test('a chart knows leads, teams and how many are below', () => {
  const { tops, seats } = small()
  expect(tops.map((seat) => seat.label)).toEqual(['Mara'])
  expect(seats.map((seat) => seat.below)).toEqual([4, 2, 0, 0, 0])
  expect(preorder(tops).map((seat) => seat.label)).toEqual(['Mara', 'Jonas', 'Omar', 'Toolmaker', 'Elif'])
  expect(above(seats[3]!).map((seat) => seat.label)).toEqual(['Mara', 'Jonas'])
  expect([isBelow(seats[3]!, seats[1]!), isBelow(seats[1]!, seats[3]!)]).toEqual([true, false])
})

test('people are found by the beginning of a name first, then by title and department', () => {
  const chart = chartOf(columnsOf([['Jürgen Groß', 'Head', 'Works', -1], ['Ann Headley', 'Clerk', 'Works', 0], ['Ben Cole', 'Headhunter', 'People', 0]]))
  const found = (typed: string) => search(chart.seats, typed).map((seat) => seat.label)
  expect(found('head')).toEqual(['Ann Headley', 'Jürgen Groß', 'Ben Cole'])
  expect(found('jurgen gross')).toEqual(['Jürgen Groß'])
  expect(found('clerk works')).toEqual(['Ann Headley'])
  expect(found('  ')).toEqual([])
})

test('a department has the highest position as its lead', () => {
  const works = departmentsOf(small(), 'en').find((one) => one.name === 'Works')
  expect(works).toMatchObject({ count: 2, open: 1, within: 'Top' })
  expect(works?.leads?.label).toBe('Jonas')
})

test.each([
  ['everything open', () => true],
  ['two levels open', (depth: number) => depth < 2],
])('no two cards lie on each other, %s', (_, isOpen) => {
  const chart = chartOf(company(1500))
  const open = new Set(chart.seats.filter((seat) => isOpen(seat.depth)).map((seat) => seat.id))
  const { places, width, height } = layout(chart.tops.length ? preorder(chart.tops, (seat) => open.has(seat.id)) : [], open)
  const sorted = places.toSorted((one, other) => one.y - other.y || one.x - other.x)
  const close = sorted.filter((one, at) => sorted[at - 1]?.y === one.y && one.x - (sorted[at - 1]?.x ?? 0) < CARD.width)
  expect(close).toEqual([])
  expect(places.length).toBe(preorder(chart.tops, (seat) => open.has(seat.id)).length)
  expect(places.every((one) => one.x >= 0 && one.x + CARD.width <= width + 1 && one.y + CARD.height <= height)).toBe(true)
})

test('the cards stand in the order in which they are read', () => {
  const { tops } = chartOf(company(300))
  const open = new Set(chartOf(company(300)).seats.filter(({ team }) => team.length > 0).map(({ id }) => id))
  const order = preorder(tops)
  expect(layout(order, open).places.map(({ seat }) => seat.id)).toEqual(order.map(({ id }) => id))
})

test('a chart that came in parts is the same as one in one piece', () => {
  const first = { ...columnsOf([['Mara', 'Director', 'Top', -1], ['Jonas', 'Head', 'Works', 0]]), total: 4 }
  const next = { ...columnsOf([['Omar', 'Shift', 'Works', 1], ['Elif', 'Head', 'Sales', 0]]), ids: [3, 4], total: 4 }
  const whole = columnsOf([['Mara', 'Director', 'Top', -1], ['Jonas', 'Head', 'Works', 0], ['Omar', 'Shift', 'Works', 1], ['Elif', 'Head', 'Sales', 0]])
  expect(chartOf(joined(first, next)).seats).toEqual(chartOf(whole).seats)
})
