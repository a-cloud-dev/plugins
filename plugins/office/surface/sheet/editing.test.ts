import { expect, test } from 'vitest'
import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { Editing } from './editing.ts'
import { SheetSession } from './session.ts'
import type { View } from './types.ts'

const cells: Record<number, string> = { 1: 'old', 2: 'older' }

function table() {
  const heard: string[] = []
  const answers: (() => void)[] = []
  let row = 0
  const seen = (): View => ({ ...session.store.get().view, active: [row, 0], cell: { ...session.store.get().view.cell, name: `A${row + 1}`, text: cells[row] ?? '' } })
  const call = (method: string, id: string, params: string) => {
    if (method !== 'act') return Promise.resolve([])
    if (id === 'surface.enter') heard.push(`A${row + 1} ${(JSON.parse(params) as { text: string }).text}`)
    row += 1
    const view = seen()
    return new Promise((done) => answers.push(() => done({ value: { ok: true }, requests: [], view })))
  }
  const session = new SheetSession({ call } as unknown as Engine, () => {})
  const editing = new Editing(session, false, false)
  const type = (text: string) => {
    if (!editing.now) editing.begin('', 'enter')
    editing.change(text, text.length)
  }
  return { heard, editing, type, answer: async () => (answers.shift()?.(), new Promise((done) => setTimeout(done))) }
}

test('what is typed before the last answer came replaces the cell, the old text does not come back', async () => {
  const { heard, editing, type, answer } = table()
  type('1')
  void editing.commit('down')
  type('2')
  await answer()
  expect(editing.now?.text).toBe('2')
  void editing.commit('down')
  type('3')
  await answer()
  void editing.commit('down')
  expect(heard).toEqual(['A1 1', 'A2 2', 'A3 3'])
})

test('F2 before the last answer came opens the cell that is reached with its text', async () => {
  const { editing, type, answer } = table()
  type('1')
  void editing.commit('down')
  editing.begin(null, 'edit')
  await answer()
  expect(editing.now?.text).toBe('old')
})

test('what is typed right after a click is entered behind the click, however long it takes', async () => {
  const { heard, editing, type } = table()
  let clicked = () => {}
  editing.hold(new Promise<void>((done) => (clicked = done)).then(() => heard.push('click')))
  type('5')
  void editing.commit('down')
  editing.ready(() => heard.push('Delete'))
  await new Promise((done) => setTimeout(done, 5))
  expect(heard).toEqual([])
  clicked()
  await new Promise((done) => setTimeout(done, 5))
  expect(heard).toEqual(['click', 'A1 5', 'Delete'])
  editing.ready(() => heard.push('Home'))
  expect(heard.at(-1)).toBe('Home')
})
