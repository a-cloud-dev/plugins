import { afterAll, beforeAll, expect, test, vi } from 'vitest'
import { drawBlocks } from '../surface/mail/blocks.ts'
import type { Block, Cell } from '../surface/mail/types.ts'

class Part {
  className = ''
  textContent = ''
  dir = ''
  dataset: Record<string, string> = {}
  children: (Part | string)[] = []
  marks: Record<string, string> = {}
  style = { setProperty: () => undefined }
  classList = { add: (name: string) => void (this.className = `${this.className} ${name}`.trim()), toggle: () => undefined }
  constructor(readonly name: string) {}
  append(...parts: (Part | string)[]) { this.children.push(...parts) }
  setAttribute(name: string, value: string) { this.marks[name] = value }
  addEventListener() {}
}

type Drawn = { name: string; look: string; dir: string; within: Drawn[] }
const told = (part: Part): Drawn => ({ name: part.name, look: part.className, dir: part.dir, within: part.children.flatMap((one) => (one instanceof Part ? [told(one)] : [])) })
const everyone = (parts: Drawn[]): Drawn[] => parts.flatMap((part) => [part, ...everyone(part.within)])

beforeAll(() => void vi.stubGlobal('document', { createElement: (name: string) => new Part(name) }))
afterAll(() => void vi.unstubAllGlobals())

const words = (text: string, more: Partial<Block> = {}): Block => ({ kind: 'paragraph', spans: [{ text }], ...more })
const table = (cells: Block[][], layout = false): Block => ({ kind: 'table', table: { layout, rows: [cells.map((blocks): Cell => ({ blocks }))] } })
const drawn = (...blocks: Block[]) => (drawBlocks(blocks, 'Quoted', { follow: () => undefined, keyOf: () => '' }) as unknown[]).flatMap((one) => (one instanceof Part ? [told(one)] : []))

test('a table of data stands in a frame of its own, also inside a letter', () => {
  const prices = table([[words('Berth')], [words('900 EUR')]])
  expect(drawn(prices)).toMatchObject([{ name: 'div', look: 'wide', within: [{ name: 'table', look: 'lined' }] }])
  const letter = drawn(table([[prices]], true))
  expect(letter).toMatchObject([{ name: 'table', look: '' }])
  expect(everyone(letter).filter((part) => part.look === 'wide').map((part) => part.within[0]?.look)).toEqual(['lined'])
})

test('text, bullets, tables and quotes from the right stand on the right', () => {
  const rtl = true
  const all = drawn(words('مرحبا', { rtl }), { kind: 'item', marker: '•', spans: [{ text: 'واحد' }], rtl }, table([[words('السعر', { rtl })]]), words('كتب:', { rtl }), words('أين؟', { rtl, quote: 1 }))
  expect(all.slice(0, 2).map((part) => part.dir)).toEqual(['rtl', 'rtl'])
  for (const name of ['table', 'details', 'blockquote']) expect(everyone(all).find((part) => part.name === name)?.dir).toBe('rtl')
  expect(drawn(words('Hello'), table([[words('Price')]])).map((part) => part.within[0]?.dir || part.dir)).toEqual(['auto', ''])
})
