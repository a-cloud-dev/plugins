import { expect, test } from 'vitest'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const FAMILIES: Record<string, string[]> = {
  'access.': ['none', 'view', 'comment', 'edit'],
  'cover.': ['none', 'sky', 'mint', 'sand', 'rose', 'plum', 'night', 'forest', 'stone'],
  'edit.': ['saved', 'saving', 'unsaved', 'failed', 'fresh'],
  'panel.': ['info', 'note', 'warning', 'success'],
  'people.': ['user', 'group'],
  'page.': ['trashed', 'archived'],
  'page.is.': ['trashed', 'archived'],
  'page.star.': ['on', 'off'],
  'page.watch.': ['on', 'off'],
  'restrict.': ['view', 'edit', 'viewHint', 'editHint'],
  'restrict.everyone.': ['view', 'edit'],
  'restrict.inherited.': ['view', 'edit'],
  'role.': ['view', 'comment', 'edit', 'admin'],
  'space.': ['star.on', 'star.off', 'watch.on', 'watch.off'],
  'starter.': ['blank', 'knowledge', 'project', 'team'],
}

const WORDS = new Set(['trashed', 'none', 'page', 'on', 'off'])

const sources = import.meta.glob(['./**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(sources).join('\n')

const calls = [...source.matchAll(/\bt\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].map((found) => found[1] ?? '')
const plain = calls.flatMap((call) => [...call.matchAll(/'([\w.]+)'/g)].map((found) => found[1] ?? ''))
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))

test('both languages have the same texts', () => {
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page asks for', (_, texts) => {
  const missing = [...plain, ...composed].filter((key) => !(key in texts) && !WORDS.has(key))
  expect(missing).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = [...source.matchAll(/`([a-z][\w.]*\.)\$\{/g)].map((found) => found[1] ?? '')
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES))).toEqual([])
})
