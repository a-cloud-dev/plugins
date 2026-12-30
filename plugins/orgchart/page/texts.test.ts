import { expect, test } from 'vitest'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const FIELDS = ['people', 'title', 'department', 'lead', 'second', 'deputy', 'place', 'address', 'phone', 'since', 'roles']
const HEADS = FIELDS.map((field) => (field === 'people' ? 'name' : field))
const FAMILIES: Record<string, string[]> = {
  'nav.': ['chart', 'departments', 'people', 'changes', 'exchange', 'export'],
  'tree.': ['tree', 'tools', 'around', 'openAll', 'closeAll', 'zoomOut', 'zoomIn', 'fit', 'open', 'close', 'show', 'below', 'moveTo', 'moveTo.menu', 'card', 'edit', 'add', 'export'],
  'field.': FIELDS,
  'export.': ['pdf', 'png', 'csv', 'across', 'upright'],
  'export.pages.': ['several', 'one'],
  'export.failed.': ['large', 'broken', 'write'],
  'heads.': HEADS.flatMap((head) => [head, `${head}.is`]),
  'problem.': ['empty', 'twice', 'day', 'self', 'unknown', 'several', 'circle', 'roles'],
  'did.': ['added', 'changed', 'moved', 'removed', 'undone', 'imported', 'planned'],
  'role.': ['view', 'edit', 'manage'].flatMap((role) => [role, `${role}.is`]),
}

const sources = import.meta.glob(['./**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(sources).join('\n')
const found = (pattern: RegExp) => [...source.matchAll(pattern)].map((one) => one[1] ?? '')
const calls = found(/\b(?:t|fill|many)\(([^()]*)/g).flatMap((call) => [...call.matchAll(/'([\w.]+)'/g)].map((one) => one[1] ?? ''))
const counted = found(/\bmany\('([\w.]+)'/g).flatMap((key) => [key, `${key}.one`])
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))
const NOT_KEYS = new Set(['add', 'edit', 'date', 'imported', 'planned', ''])

test('both languages have the same texts with the same gaps', () => {
  const gaps = (texts: Record<string, string>) => Object.fromEntries(Object.entries(texts).map(([key, text]) => [key, [...new Set(text.match(/\{\w+\}/g))].sort()]))
  expect(gaps(de)).toEqual(gaps(en))
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page asks for', (_, texts) => {
  expect([...calls, ...counted, ...composed].filter((key) => !(key in texts) && !NOT_KEYS.has(key))).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = found(/`([a-z][\w.]*\.)\$\{/g)
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES))).toEqual([])
})

test('no text is left over', () => {
  const used = new Set([...calls, ...counted, ...composed, ...found(/'([\w.]+)'/g)])
  expect(Object.keys(en).filter((key) => !used.has(key))).toEqual([])
})
