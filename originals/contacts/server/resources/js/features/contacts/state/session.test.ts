import { describe, expect, it } from 'vitest'
import type { ContactChanges } from '@/types/api'
import { ContactsSession } from './session'

function changes(changeId: string): ContactChanges {
  return { changeId, changes: [] }
}

function session() {
  const undone: string[] = []
  const created = new ContactsSession({
    undo: (token) => {
      undone.push(token)
      return Promise.resolve(changes(`${token}-back`))
    },
  })
  return { created, undone }
}

describe('ContactsSession', () => {
  it('undoes and redoes through the tokens the server hands out', async () => {
    const { created, undone } = session()
    created.commit('Delete Ada', changes('t1'))
    expect((await created.undo())?.label).toBe('Delete Ada')
    expect(created.getSnapshot().redoStack).toEqual([{ label: 'Delete Ada', tokens: ['t1-back'] }])
    await created.redo()
    expect(undone).toEqual(['t1', 't1-back'])
    expect(created.getSnapshot().undoStack).toEqual([{ label: 'Delete Ada', tokens: ['t1-back-back'] }])
  })

  it('clears redo on a new change', async () => {
    const { created } = session()
    created.commit('a', changes('t1'))
    await created.undo()
    expect(created.getSnapshot().redoStack).toHaveLength(1)
    created.commit('b', changes('t2'))
    expect(created.getSnapshot().redoStack).toEqual([])
  })

  it('undoes a change made of several cards as one step', async () => {
    const { created, undone } = session()
    created.commit('Delete 2', [changes('a'), changes('b')])
    await created.undo()
    expect(undone).toEqual(['b', 'a'])
    expect(created.getSnapshot().undoStack).toEqual([])
  })

  it('does nothing when there is nothing to undo', async () => {
    const { created, undone } = session()
    expect(await created.undo()).toBeNull()
    expect(undone).toEqual([])
  })

  it('keeps the stack when the server refuses the undo', async () => {
    const refusing = new ContactsSession({ undo: () => Promise.reject(new Error('409')) })
    refusing.commit('a', changes('t1'))
    await expect(refusing.undo()).rejects.toThrow('409')
    expect(refusing.getSnapshot().undoStack).toHaveLength(1)
  })
})
