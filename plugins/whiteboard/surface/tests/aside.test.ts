import { describe, expect, it } from 'vitest'
import { opened } from '../file/read.ts'
import { isCut } from '../file/aside.ts'
import { written } from '../file/write.ts'
import { slim, thingOf } from '../model/check.ts'
import { packed, stepOf, type Changes } from '../model/change.ts'
import { PLAIN, type Thing } from '../model/thing.ts'

const measure = (text: string, size: number): number => text.length * size * 0.5
const BMP = 'data:image/bmp;base64,AAAA'
const ICO = 'data:image/x-icon;base64,BBBB'
const LONG = 'Boats and music. '.repeat(900)
const base = { x: 1, y: 2, width: 30, height: 40, angle: 0, strokeColor: '#1971c2', backgroundColor: 'transparent', strokeWidth: 1, strokeStyle: 'solid', opacity: 100, groupIds: [], frameId: null, roundness: null, link: null, locked: false }
const theirs = {
  type: 'excalidraw',
  appState: { viewBackgroundColor: 'ivory', gridSize: 20, gridModeEnabled: true },
  files: { b: { id: 'b', mimeType: 'image/bmp', dataURL: BMP }, i: { id: 'i', mimeType: 'image/x-icon', dataURL: ICO } },
  elements: [
    { ...base, id: 'named', type: 'rectangle', seed: 77, strokeColor: 'tomato', backgroundColor: 'rgb(255, 128, 0)', link: '/notes/7', roundness: { type: 2 }, groupIds: Array.from({ length: 30 }, (_, at) => `g${at}`) },
    { ...base, id: 'held', type: 'ellipse', boundElements: [{ type: 'text', id: 'words' }] },
    { ...base, id: 'words', type: 'text', text: `${LONG}\n`, originalText: LONG, fontSize: 20, fontFamily: 5, textAlign: 'center', verticalAlign: 'top', lineHeight: 1.15, autoResize: true, containerId: 'held', strokeColor: 'rebeccapurple' },
    { ...base, id: 'free', type: 'text', text: LONG, originalText: LONG, fontSize: 20, fontFamily: 5, textAlign: 'left', verticalAlign: 'top', lineHeight: 1.15, autoResize: true, containerId: null },
    { ...base, id: 'turned', type: 'arrow', angle: 0.5, points: [[0, 0], [30, 40]], startBinding: { elementId: 'held', focus: 0.3, gap: 7 }, endBinding: null, startArrowhead: 'bar', endArrowhead: 'triangle', elbowed: false },
    { ...base, id: 'elbow', type: 'arrow', points: [[0, 0], [30, 0], [30, 40]], startBinding: null, endBinding: null, startArrowhead: null, endArrowhead: 'arrow', elbowed: true, fixedSegments: [{ index: 2 }] },
    { ...base, id: 'bmp', type: 'image', fileId: 'b' },
    { ...base, id: 'ico', type: 'image', fileId: 'i' },
    { ...base, id: 'frame', type: 'frame', name: 'Harbour '.repeat(40) },
  ],
}
type Saved = { appState: unknown; files: Record<string, { dataURL: string }>; elements: Record<string, unknown>[] }
const isSaved = (value: unknown): value is Saved => typeof value === 'object' && value !== null && 'elements' in value

function saved(change: (thing: Thing) => Thing = (thing) => thing): Saved {
  const { things, meta, pictures } = opened(JSON.stringify(theirs))
  const { start, end } = written(things.map(change), meta, pictures, measure)
  const value: unknown = JSON.parse(start + end)
  if (!isSaved(value)) throw new Error('no board')
  return value
}
const one = (id: string, change?: (thing: Thing) => Thing) => saved(change).elements.find((element) => element.id === id)

describe('the first save of a file from Excalidraw', () => {
  it.each(theirs.elements.map((element) => [element.id, element] as const))('leaves every value of "%s"', (id, element) => {
    const placed = 'boundElements' in element ? { boundElements: [{ type: 'text', id: 'words' }, { type: 'arrow', id: 'turned' }] } : id === 'words' ? { x: expect.any(Number), y: expect.any(Number) } : {}
    expect(one(id)).toMatchObject({ ...element, ...placed })
  })

  it('leaves the pictures, the ground and the grid', () => {
    const { files, appState } = saved()
    expect([files.b?.dataURL, files.i?.dataURL]).toEqual([BMP, ICO])
    expect(appState).toEqual(theirs.appState)
  })

  it('shows what it can: colours as they are meant', () => {
    expect(opened(JSON.stringify(theirs)).things.find(({ id }) => id === 'named')?.fill).toBe('#ff8000')
  })
})

describe('a value somebody changes', () => {
  it('is the new one, and the others stay', () => {
    const changed = one('named', (thing) => ({ ...thing, stroke: '#112233', link: 'https://a.example' }))
    expect(changed).toMatchObject({ strokeColor: '#112233', link: 'https://a.example', backgroundColor: 'rgb(255, 128, 0)' })
  })

  it('takes the turn of a line with its points', () => {
    const changed = one('turned', (thing) => (thing.id === 'turned' ? { ...thing, points: [0, 0, 5, 5] } : thing))
    expect(changed).toMatchObject({ angle: 0, points: [[0, 0], [5, 5]], endArrowhead: 'triangle' })
    expect(one('turned', (thing) => ({ ...thing, x: 500 }))).toMatchObject({ x: 500, angle: 0.5, points: [[0, 0], [30, 40]] })
  })
})

describe('a text longer than this app shows', () => {
  const things = opened(JSON.stringify(theirs)).things
  it('is known as one that cannot be changed here', () => expect(things.filter(isCut).map(({ id }) => id)).toEqual(['held', 'free', 'frame']))
  it('comes back whole when its deletion is undone', () => {
    const change = (thing: Thing): Thing => thingOf(JSON.parse(JSON.stringify(slim(thing)))) ?? thing
    expect(one('free', change)?.originalText).toBe(LONG)
    expect(one('words', change)?.originalText).toBe(LONG)
  })
})

it('a strange note beside a value changes nothing it may not', () => {
  const was = { values: { id: ['x', '"free"'], type: ['image', '"text"'], isDeleted: [true, 'false'], x: 'no' }, words: { text: { deep: 1 }, id: 'y' } }
  expect(one('free', (thing) => ({ ...thing, more: { was } }))).toMatchObject({ id: 'free', type: 'text', isDeleted: false, x: 1 })
})

it('a line of very many points can be scaled and sent', () => {
  const points = Array.from({ length: 60_000 }, (_, at) => at * 1.37 - 40_000.123)
  const held: Changes = new Map([['a', { kind: 'set', patch: { points, x: 3 } }]])
  const { text, changes } = packed(held, 60_000)
  const step = stepOf(text)
  expect(new TextEncoder().encode(text).length).toBeLessThan(60_000)
  expect(changes.size).toBe(1)
  expect(step?.kind === 'changes' && step.changes.get('a')).toMatchObject({ kind: 'set', patch: { x: 3 } })
  const whole = packed(new Map([['a', { kind: 'new', thing: { ...PLAIN, id: 'a', kind: 'pen', points, text: '船'.repeat(9000) } }]]), 60_000)
  expect(new TextEncoder().encode(whole.text).length).toBeLessThan(64_000)
})
