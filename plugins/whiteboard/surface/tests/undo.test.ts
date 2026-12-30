import { describe, expect, it } from 'vitest'
import { adding, Board, removing, setting } from '../model/board.ts'
import { shifted } from '../model/order.ts'
import { Undo } from '../model/undo.ts'
import { box } from './stand.ts'

const start = () => {
  const board = new Board()
  board.begin([box('a'), box('b')])
  return { board, undo: new Undo(board) }
}

describe('taking back', () => {
  it('brings a deleted thing back, and takes it away again', () => {
    const { board, undo } = start()
    undo.run(removing(['a']))
    undo.undo()
    expect(board.get('a')).toEqual(box('a'))
    undo.redo()
    expect(board.get('a')).toBeUndefined()
  })

  it('leaves alone what somebody else changed since', () => {
    const { board, undo } = start()
    undo.run(setting([['a', { x: 10, fill: '#ffffff' }]]))
    board.arrive(1, setting([['a', { x: 10, fill: '#ffffff' }]]), true)
    board.arrive(2, setting([['a', { x: 99 }]]))
    board.drop()
    board.give()
    board.arrive(3, setting([['a', { fill: '#ffffff' }]]))
    undo.undo()
    expect(board.get('a')).toMatchObject({ x: 99, fill: 'transparent' })
  })

  it('counts what was written in one go as one step', () => {
    const { board, undo } = start()
    undo.run(adding([box('n')]))
    undo.amend(setting([['n', { text: 'Bo' }]]))
    undo.amend(setting([['n', { text: 'Boats' }]]))
    undo.undo()
    expect(board.get('n')).toBeUndefined()
    undo.redo()
    expect(board.get('n')?.text).toBe('Boats')
  })
})

describe('the order', () => {
  const row = ['a0', 'a1', 'a2', 'a3'].map((z, at) => box(`t${at}`, { z }))
  const order = (moved: Map<string, string>) => row.map((thing) => ({ ...thing, z: moved.get(thing.id) ?? thing.z })).sort((first, second) => (first.z < second.z ? -1 : 1)).map(({ id }) => id)

  it('goes one up', () => expect(order(shifted(row, new Set(['t0', 't1']), true))).toEqual(['t2', 't0', 't1', 't3']))
  it('goes one down', () => expect(order(shifted(row, new Set(['t2', 't3']), false))).toEqual(['t0', 't2', 't3', 't1']))
  it('stays at the top', () => expect(shifted(row, new Set(['t3']), true).size).toBe(0))
})
