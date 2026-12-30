import { describe, expect, it } from 'vitest'
import { aligned, columns, grid, rotated, scaled, snapped, spread, stretched, stretchedAlone } from '../model/arrange.ts'
import { bounds, hits, joints, path } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import { box } from './stand.ts'

const none = () => undefined
const A = box('a')
const B = box('b', { x: 300, y: 40, w: 50 })
const C = box('c', { x: 150, y: 400, h: 20 })

describe('several things', () => {
  it('stand on one side', () => {
    expect([...aligned([A, B, C], 'right', none).values()].map(({ x }) => x)).toEqual([250, 300, 250])
    expect([...aligned([A, B, C], 'top', none).values()].map(({ y }) => y)).toEqual([0, 0, 0])
  })

  it('move as one when they are a group', () => {
    const group = [box('a', { groups: ['g'] }), box('b', { x: 200, groups: ['g'] })]
    const moved = aligned([...group, box('c', { x: 500 })], 'right', none)
    expect((moved.get('b')?.x ?? 0) - (moved.get('a')?.x ?? 0)).toBe(200)
  })

  it('have the same space between them', () => {
    const moved = spread([A, B, box('c', { x: 500 })], true, none)
    expect(moved.get('b')?.x).toBe(275)
  })

  it('stand in rows without lying on each other', () => {
    const moved = [...grid([A, B, C, box('d', { x: 900 })], none).values()]
    expect(new Set(moved.map(({ x, y }) => `${x}/${y}`)).size).toBe(4)
  })

  it('stand in one column for each colour', () => {
    const notes = ['#a', '#b', '#a'].map((fill, at) => box(`n${at}`, { fill, x: at * 10 }))
    const moved = columns(notes, ({ fill }) => fill)
    expect(moved.get('n0')?.x).toBe(moved.get('n2')?.x)
    expect(moved.get('n1')?.x).not.toBe(moved.get('n0')?.x)
  })
})

describe('changing the size', () => {
  it('keeps the other side where it is', () => expect(stretched(A, { x: -1, y: 0 }, { x: 20, y: 0 }, false, false)).toEqual({ x: 20, y: 0, w: 80, h: 100 }))
  it('keeps the shape when asked', () => expect(stretched(A, { x: 1, y: 1 }, { x: 100, y: 5 }, true, false)).toMatchObject({ w: 200, h: 200 }))

  it('keeps the far corner of a turned thing', () => {
    const turnedThing = box('t', { angle: Math.PI / 2 })
    const patch = stretchedAlone(turnedThing, { x: 1, y: 0 }, { x: 0, y: 50 }, false, false)
    const before = bounds(turnedThing, none)
    const now = bounds({ ...turnedThing, ...patch }, none)
    expect(now.y).toBeCloseTo(before.y)
    expect(now.h).toBeCloseTo(150)
  })

  it('takes strokes and words along', () => {
    const pen = box('p', { kind: 'pen', points: [0, 0, 100, 100] })
    const words = box('w', { kind: 'text', size: 20 })
    const moved = scaled([pen, words], { x: 0, y: 0, w: 100, h: 100 }, { x: 0, y: 0, w: 200, h: 200 })
    expect(moved.get('p')?.points).toEqual([0, 0, 200, 200])
    expect(moved.get('w')?.size).toBe(40)
  })
})

describe('turning', () => {
  it('comes back after four quarters', () => {
    let thing: Thing = box('a', { x: 40, kind: 'line', points: [0, 0, 30, 10] })
    for (let nth = 0; nth < 4; nth += 1) thing = { ...thing, ...rotated([thing], { x: 0, y: 0 }, Math.PI / 2).get('a') }
    expect(thing).toMatchObject({ x: 40, y: 0, points: [0, 0, 30, 10] })
  })
})

describe('an arrow', () => {
  const things = new Map([A, B].map((thing) => [thing.id, thing]))
  const find = (id: string) => things.get(id)
  const arrow = box('l', { kind: 'line', points: [0, 0, 10, 10], start: { id: 'a', fx: 0.5, fy: 0.5 }, end: { id: 'b', fx: 0, fy: 0.5 } })

  it('follows what it is tied to', () => {
    const [start, end] = joints(arrow, find)
    expect(start?.x).toBeGreaterThan(100)
    expect(end).toEqual({ x: 300, y: 90 })
    things.set('b', { ...B, x: 600 })
    expect(joints(arrow, find)[1]).toEqual({ x: 600, y: 90 })
  })

  it('stays when what it was tied to is gone', () => expect(joints(arrow, none)).toEqual([{ x: 0, y: 0 }, { x: 10, y: 10 }]))
  it('has corners when it runs square', () => expect(path({ ...arrow, start: null, end: null, points: [0, 0, 100, 50], route: 'elbow' }, none)).toHaveLength(4))
  it('is hit on its line only', () => {
    const line = { ...arrow, start: null, end: null, points: [0, 0, 100, 100] }
    expect(hits(line, { x: 50, y: 52 }, 4, none)).toBe(true)
    expect(hits(line, { x: 90, y: 10 }, 4, none)).toBe(false)
  })
})

describe('a thing being moved', () => {
  it('stops at the edge of another', () => expect(snapped({ x: 297, y: 0, w: 100, h: 100 }, [B], 6)).toMatchObject({ dx: 3, dy: 0 }))
  it('goes on where nothing is near', () => expect(snapped({ x: 700, y: 900, w: 1, h: 1 }, [B], 6).guides).toEqual([]))
})
