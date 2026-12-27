import { expect, test } from 'vitest'
import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { SlidesSession, type Press } from './session.ts'

const at = (kind: Press['kind'], x: number): Press => ({ kind, x, y: 1, mods: { shift: false, alt: false, cmd: false }, tol: 1 })

function slow() {
  const heard: string[] = []
  const call = async (method: string, id: string, params: string) => {
    if (method !== 'act') return []
    const { events, text, key } = JSON.parse(params) as { events?: Press[]; text?: string; key?: string }
    heard.push(id === 'office.point' ? (events ?? []).map(({ kind, x }) => `${kind} ${x}`).join(', ') : (text ?? key ?? id))
    await new Promise((done) => setTimeout(done, 5))
    return { value: null, requests: [], view: {} }
  }
  const session = new SlidesSession({ call } as unknown as Engine, () => {})
  return { heard, session }
}

test('a key pressed right after a click waits behind the click', async () => {
  const { heard, session } = slow()
  void session.press(at('down', 1))
  void session.press(at('up', 1))
  void session.press(at('down', 2))
  void session.press(at('doubleClick', 2))
  await session.run('office.key', { key: 'Delete' })
  expect(heard).toEqual(['down 1', 'up 1, down 2, doubleClick 2', 'Delete'])
})

test('letters stand between the clicks they were typed between', async () => {
  const { heard, session } = slow()
  void session.press(at('down', 1))
  void session.press(at('up', 1))
  session.type('a')
  session.type('b')
  void session.press(at('down', 3))
  session.type('c')
  await session.run('office.key', { key: 'Home' })
  expect(heard).toEqual(['down 1', 'up 1', 'a', 'b', 'down 3', 'c', 'Home'])
})

test('a step in turn sees what the one before it left', async () => {
  let slide = 0
  const call = async (method: string, id: string) => {
    if (method !== 'act') return []
    if (id === 'slide.go') slide += 1
    await new Promise((done) => setTimeout(done, 5))
    return { value: null, requests: [], view: { slide } }
  }
  const session = new SlidesSession({ call } as unknown as Engine, () => {})
  const seen: number[] = []
  const go = (view: { slide: number }) => (seen.push(view.slide), session.run('slide.go'))
  await Promise.all([session.inTurn(go), session.inTurn(go), session.inTurn(go)])
  expect(seen).toEqual([0, 1, 2])
})
