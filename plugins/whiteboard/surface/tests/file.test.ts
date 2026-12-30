import { describe, expect, it } from 'vitest'
import { opensOf } from '../model/check.ts'
import { opened, things } from '../file/read.ts'
import { elements, written } from '../file/write.ts'
import type { Measure } from '../model/layout.ts'
import { FORMS, INK, PLAIN, type Thing } from '../model/thing.ts'

const measure: Measure = (text, size) => text.length * size * 0.5
const box = (id: string, z: string, part: Partial<Thing>): Thing => ({ ...PLAIN, id, z, x: 10, y: 20, w: 200, h: 120, ...part })

const EVERY: Thing[] = [
  box('frame', 'a0', { kind: 'frame', text: 'Week one', w: 900, h: 600 }),
  box('note', 'a1', { kind: 'note', text: 'Boats in the harbour', size: 0, fill: '#ffe083', stroke: 'transparent', by: 'Pia Nord', frame: 'frame', groups: ['g1', 'g2'] }),
  box('large', 'a2', { kind: 'note', text: 'Set by hand', size: 30, align: 'left', locked: true }),
  ...FORMS.map((form, at) => box(form, `a${'3456789A'[at]}`, { form, text: at % 2 === 0 ? `A ${form}\nwith two lines` : '', size: 16, ink: '#e5484d', angle: 0.5, dash: 'dashed' })),
  box('text', 'b00', { kind: 'text', text: 'Only words', size: 28, align: 'right', fixed: true, link: 'https://example.org/' }),
  box('line', 'b01', { kind: 'line', points: [0, 0, 50, 60, 100, 10], route: 'curved', opacity: 40 }),
  box('arrow', 'b02', { kind: 'line', points: [0, 0, 100, 10], head: 'arrow', tail: 'dot', route: 'elbow', start: { id: 'note', fx: 0.5, fy: 0.5 }, end: { id: 'oval', fx: 0, fy: 0.5 } }),
  box('pen', 'b03', { kind: 'pen', points: [0, 0, 1.25, 3.5, 9, 9], width: 4, stroke: '#30a46c' }),
  box('marker', 'b04', { kind: 'pen', points: [0, 0, 9, 9], width: 20, marker: true, opacity: 50 }),
  box('picture', 'b05', { kind: 'picture', picture: 'p1' }),
]

describe('a board in its file', () => {
  it('comes back as it was', () => {
    const pictures = new Map([['p1', 'data:image/png;base64,AAAA']])
    const { start, end } = written(EVERY, { paper: '#f5f5f5', timer: null }, pictures, measure)
    const back = opened(start + end)
    expect(back.things).toEqual(EVERY)
    expect(back.pictures).toEqual(pictures)
    expect(back.meta).toEqual({ paper: '#f5f5f5', timer: null })
  })

  it('leaves out pictures nobody shows any more', () => {
    const { start } = written([], {}, new Map([['p1', 'data:image/png;base64,AAAA']]), measure)
    expect(start).not.toContain('AAAA')
  })

  it('names its arrows and its words on what they belong to', () => {
    const note = elements(EVERY, measure).find(({ id }) => id === 'note')
    expect(note?.boundElements).toEqual([{ type: 'text', id: 'note-t' }, { type: 'arrow', id: 'arrow' }])
  })
})

describe('a file of Excalidraw', () => {
  const theirs = [
    { id: 'r', type: 'rectangle', x: 1, y: 2, width: 30, height: 40, angle: 0, strokeColor: '#1971c2', backgroundColor: '#a5d8ff', fillStyle: 'hachure', strokeWidth: 1, strokeStyle: 'dotted', roughness: 2, opacity: 100, groupIds: [], frameId: null, roundness: { type: 3, value: 8 }, seed: 5, version: 9, isDeleted: false, boundElements: [{ type: 'text', id: 'words' }], customData: { other: { kept: 1 } } },
    { id: 'words', type: 'text', x: 3, y: 4, width: 10, height: 10, text: 'two\nlines', originalText: 'two lines', fontSize: 20, fontFamily: 5, textAlign: 'center', verticalAlign: 'middle', containerId: 'r', strokeColor: '#1e1e1e' },
    { id: 'web', type: 'embeddable', x: 0, y: 0, width: 5, height: 5, link: 'https://example.org', unknown: { deep: [1, 2] } },
    { id: 'gone', type: 'ellipse', isDeleted: true },
  ]

  it('is shown with its words in one thing', () => {
    const [box, web, ...rest] = things(theirs)
    expect(rest).toEqual([])
    expect(box).toMatchObject({ kind: 'shape', form: 'round', text: 'two lines', dash: 'dotted', ink: INK, fill: '#a5d8ff' })
    expect(web?.kind).toBe('other')
  })

  it('keeps what this app does not know', () => {
    const [box, words, web] = elements(things(theirs), measure)
    expect(box).toMatchObject({ fillStyle: 'hachure', roughness: 2, customData: { other: { kept: 1 } } })
    expect(words).toMatchObject({ id: 'words', fontFamily: 5, containerId: 'r' })
    expect(web).toMatchObject({ type: 'embeddable', unknown: { deep: [1, 2] } })
  })
})

describe('a file nobody can trust', () => {
  it('with nothing in it is an empty board', () => expect(opened('\n').things).toEqual([]))

  it.each(['{}', '[]', 'null', '{"elements":3}'])('%s is refused', (text) => expect(() => opened(text)).toThrow())

  it('loses what is no picture, no colour and no address', () => {
    const { things: held, pictures } = opened(JSON.stringify({ elements: [{ id: 'a', type: 'rectangle', x: 'x', width: -5, strokeColor: 'url(https://bad)', link: 'javascript:alert(1)', angle: null }, 4, null, { type: 'text' }], files: { a: { dataURL: 'data:text/html;base64,AAAA' }, b: { dataURL: 'https://bad' } } }))
    expect(held).toHaveLength(1)
    expect(held[0]).toMatchObject({ x: 0, w: 0, stroke: INK, link: null, angle: 0 })
    expect(pictures.size).toBe(0)
  })

  it('offers only links that lead to the web or to a mail', () => {
    const offered = ['https://a.example', 'mailto:a@b.example', 'http://a.example', 'javascript:alert(1)', ' https://a.example', 'data:text/html,x', 'httpsx://a', null].map(opensOf)
    expect(offered).toEqual(['https://a.example', 'mailto:a@b.example', null, null, null, null, null, null])
  })

  it('keeps numbers, words and lists within limits', () => {
    const wide = { id: 'a', type: 'rectangle', x: 1e300, y: -1e300, width: 1e300, height: 1, strokeWidth: 1e9, opacity: -4, groupIds: Array.from({ length: 900 }, (_, at) => `g${at}`), link: 'file:///etc/passwd' }
    const words = { id: 'w', type: 'text', text: '<img src=https://bad onerror=alert(1)>'.repeat(5000), fontSize: 1e12 }
    const [box, text] = things([wide, words])
    if (!box || !text) throw new Error('lost')
    for (const value of [box.x, box.y, box.w, box.width, text.size]) expect(Math.abs(value)).toBeLessThanOrEqual(10_000_000)
    expect(box.opacity).toBeGreaterThanOrEqual(0)
    expect(box.groups.length).toBeLessThanOrEqual(20)
    expect(box.link).toBeNull()
    expect(text.text.length).toBeLessThanOrEqual(10_000)
  })

  it('may use one name twice and point in circles', () => {
    const { things: held } = opened(JSON.stringify({ elements: [
      { id: 'a', type: 'frame', frameId: 'b' },
      { id: 'b', type: 'frame', frameId: 'a' },
      { id: 'b', type: 'ellipse' },
      { id: 't', type: 'text', text: 'x', containerId: 't' },
      { id: 'l', type: 'arrow', points: [[0, 0], [5, 5]], startBinding: { elementId: 'l' }, endBinding: { elementId: 'nobody' } },
    ] }))
    expect(new Set(held.map(({ id }) => id)).size).toBe(held.length)
    expect(() => written(held, {}, new Map(), measure)).not.toThrow()
  })

  it('may hold too much', () => {
    const many = JSON.stringify({ elements: Array.from({ length: 50_001 }, (_, at) => ({ id: `e${at}`, type: 'ellipse' })) })
    expect(() => opened(many)).toThrow()
  })

  it('may be deep', () => {
    const deep = `{"elements":[{"id":"a","type":"rectangle","more":${'['.repeat(50_000)}${']'.repeat(50_000)}}]}`
    expect(opened(deep).things).toHaveLength(1)
  })
})
