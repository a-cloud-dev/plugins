import { expect, describe, it } from 'vitest'
import { PDFDocument } from 'pdf-lib'
import { bounds } from '../model/geometry.ts'
import { PLAIN, type Thing } from '../model/thing.ts'
import { wayOf } from '../out/out.ts'
import { pdfOf } from '../out/pdf.ts'
import { pages, whole } from '../out/pieces.ts'
import { scaleOf } from '../out/picture.ts'
import { svgOf } from '../out/svg.ts'

const box = (id: string, more: Partial<Thing> = {}): Thing => ({ ...PLAIN, id, w: 100, h: 60, ...more })
const measure = (text: string, size: number): number => text.length * size * 0.5
const source = { find: () => undefined, measure, label: ({ text }: Thing) => text, picture: () => null }
const piece = { name: '', rect: { x: 0, y: 0, w: 200, h: 100 } }
const JPEG = '/9j/4AAQSkZJRgABAQEASABIAAD/2wBDAP//////////////////////////////////////////////////////////////////////////////////////wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAAA//EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AN//Z'

describe('a drawing for other programs', () => {
  it('shows every kind of thing', () => {
    const things = [box('n', { kind: 'note', text: 'One\ntwo' }), box('o', { form: 'oval' }), box('s', { form: 'star', angle: 1 }), box('l', { kind: 'line', points: [0, 0, 50, 50], head: 'arrow', tail: 'dot', dash: 'dashed' }), box('p', { kind: 'pen', points: [0, 0, 5, 5, 9, 2], marker: true, opacity: 40 }), box('f', { kind: 'frame', text: 'Plan' })]
    const drawing = svgOf(things, piece, '#ffffff', source)
    for (const part of ['<rect', '<ellipse', '<polygon', '<circle', '<path', 'stroke-dasharray', 'rotate(', 'opacity="0.4"', '>One</tspan>', '>two</tspan>', '>Plan</text>']) expect(drawing).toContain(part)
  })

  it('never lets words become part of the drawing', () => {
    const things = [box('n', { kind: 'note', text: '</text><script>alert(1)</script>\u0000' }), box('f', { kind: 'frame', text: '"><image href=x>' }), box('c', { fill: '"/><script>', stroke: '" onload="x' })]
    const drawing = svgOf(things, piece, '"><script>', source)
    expect(drawing).not.toMatch(/<script|<image|onload="|\u0000/)
  })

  it('takes only pictures that stand in the file', () => {
    const shown = (url: string): string => svgOf([box('p', { kind: 'picture', picture: 'k' })], piece, '#fff', { ...source, picture: () => url })
    expect(shown('data:image/png;base64,AAAA')).toContain('<image')
    for (const url of ['https://example.org/a.png', 'data:image/svg+xml;base64,AAAA', 'data:image/png;base64,AA"><script>']) expect(shown(url)).not.toContain('<image')
  })
})

describe('what goes out', () => {
  it('has a page for each frame and words that can be found', async () => {
    const jpeg = Uint8Array.from(atob(JPEG), (letter) => letter.charCodeAt(0)).buffer
    const sheet = { piece, jpeg, things: [box('n', { kind: 'note', text: 'Grüße 你好 (all)' })] }
    const made = await PDFDocument.load(await pdfOf([sheet, { ...sheet, piece: { name: '', rect: { x: 0, y: 0, w: 90_000, h: 10 } } }], 'Fair', measure))
    expect(made.getPages().map((page) => Math.round(page.getWidth()))).toEqual([150, 14_000])
    expect(made.getTitle()).toBe('Fair')
  })

  it('is one page for a board without a frame', () => {
    const stage = { grown: 0, bounds({ x, y, w, h }: Thing) { return { x, y, w: w + this.grown, h } } }
    expect(pages(stage, [box('n'), box('m', { x: 300 })])).toEqual([{ name: '', rect: { x: -24, y: -24, w: 448, h: 108 } }])
  })

  it('keeps the name of a frame in the picture and the picture within limits', () => {
    const all = whole([box('f', { kind: 'frame' })], (thing) => bounds(thing, () => undefined))
    expect(all?.rect).toEqual({ x: -24, y: -50, w: 148, h: 134 })
    const wide = { name: '', rect: { x: 0, y: 0, w: 400_000, h: 20_000 } }
    expect(400_000 * scaleOf(wide, 2)).toBeLessThanOrEqual(8000)
    expect(scaleOf(piece, 2)).toBe(2)
    expect(whole([], () => piece.rect)).toBeNull()
  })

  it('knows its ways', () => expect(['out pdf', 'out exe', 7].map(wayOf)).toEqual(['pdf', null, null]))
})
