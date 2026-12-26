import { expect, test } from 'vitest'
import { blocksOf, keysIn, labelIn } from './shared/blocks.ts'
import { paragraph, text } from './shared/doc.ts'
import { marked, within } from './shared/passage.ts'
import type { Remark } from './shared/types.ts'

const t = (key: string) => key
const app = (key: string) => ({ type: 'appBlock', attrs: { key } })
const doc = (...content: object[]) => ({ type: 'doc', content: content as ReturnType<typeof paragraph>[] })

test('the blocks of a text are found wherever they stand', () => {
  expect(keysIn(doc(app('children'), { type: 'panel', content: [app('tasks'), app('children')] }))).toEqual(['children', 'tasks'])
  expect(keysIn(null)).toEqual([])
})

test('a block shows what the server gave, one still loading its name, and the others are offered', () => {
  const fill = { key: 'include:4', name: 'Tides', links: [{ title: 'Tides', path: '/pages/4', note: '' }], doc: null, is_there: true }
  const all = blocksOf(t, ['include:4', 'label:crane'], [fill], [{ key: 'label:crane', name: 'crane' }, { key: 'label:pier', name: 'pier' }])
  expect(all[0]).toMatchObject({ title: 'Tides', links: [{ title: 'Tides', to: '/pages/4' }] })
  expect(all[1]).toEqual({ key: 'label:crane', label: 'block.label: crane', offered: false })
  expect(all.filter((one) => one.offered !== false).map((one) => one.key)).toEqual(['include:4', 'children', 'tasks', 'late', 'below', 'mine', 'recent', 'posts', 'label:pier'])
  expect(blocksOf(t, [], [{ ...fill, is_there: false }])[0]).toMatchObject({ label: 'block.gone', offered: false })
})

test('a quote over several blocks keeps the part in the first', () => {
  const held = doc(paragraph(text('Boats stay at pier B.')), paragraph(text('Until April.')))
  expect(within(held, { quote: 'at pier B.', block: null }).quote).toBe('at pier B.')
  expect(within(held, { quote: 'pier B.\nUntil', block: 'x' })).toEqual({ quote: 'pier B.', block: 'x' })
  expect(within(held, { quote: 'elsewhere', block: null }).quote).toBe('elsewhere')
})

test('open threads with a quote are marked, a resolved one only while it is open', () => {
  const remark = (id: number, more: Partial<Remark>) => ({ id, parent: null, quote: 'pier', block: null, resolved_at: null, ...more }) as Remark
  const all = [remark(1, {}), remark(2, { resolved_at: 'x' }), remark(3, { quote: null }), remark(4, { parent: 1 })]
  expect(marked(all, null)).toEqual([{ id: 1, quote: 'pier', active: false }])
  expect(marked(all, 2).map((one) => one.id)).toEqual([1, 2])
})

test('a label is read from the key of its block', () => {
  expect(labelIn('label:crane')).toBe('crane')
  expect(labelIn('label:k:fc:che:20:oben')).toBe('küche oben')
  expect(labelIn('label:a:zz:b')).toBe('ab')
  expect(labelIn('todo:k:fc:che')).toBe('küche')
  expect(labelIn('children')).toBe('')
  const [shown] = blocksOf(t, ['label:pier'], [])
  expect(shown?.label).toBe('block.label: pier')
  const [page] = blocksOf(t, ['include:9'], [])
  expect(page?.label).toBe('block.include')
})
