import { expect, test } from 'vitest'
import { COLUMNS } from './parts/table.ts'
import { EXTRAS } from './shared/draft.ts'
import { KINDS } from './shared/people.ts'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const ACTIONS = ['created', 'changed', 'deleted', 'starred', 'unstarred', 'labelled', 'label_renamed', 'label_deleted', 'moved', 'copied', 'merged', 'imported', 'undone', 'restored', 'rolled_back']

const FAMILIES: Record<string, string[]> = {
  'did.': ACTIONS,
  'event.': [...ACTIONS, 'removed'],
  'elsewhere.': ['created', 'changed', 'removed'],
  'kind.': [...new Set(Object.values(KINDS).flat())],
  'column.': ['name', ...COLUMNS],
  'back.': ['ten', 'hour', 'yesterday', 'week'],
  'role.': ['view', 'edit', 'manage', 'owner'],
  'party.': ['everyone', 'unknown'],
  'format.': ['vcard', 'vcard4', 'google', 'outlook'],
  'format.short.': ['vcard', 'vcard4', 'google', 'outlook'],
  'import.why.': ['unreadable', 'nameless', 'group', 'empty', 'invalid', 'private'],
  'look.': ['new', 'known', 'same', 'same_name', 'other_name'],
  'merge.by.': ['e', 'p', 'n'],
  'colour.': ['blue', 'gray', 'amber', 'indigo', 'green', 'red', 'violet', 'orange', 'teal', 'pink'],
  'crop.': ['choose', 'drop', 'zoom', 'use', 'cancel', 'move', 'broken', 'other'],
  'extra.': EXTRAS,
  'address.': ['street', 'extended', 'code', 'city', 'region', 'country'],
  'field.': ['name', 'prefix', 'given', 'middle', 'family', 'suffix', 'phonetic_given', 'phonetic_family', 'nickname', 'file_as', 'company', 'department', 'job', 'email', 'phone', 'address', 'site', 'chat', 'birthday', 'date', 'relation', 'custom', 'notes'],
}

const WORDS = new Set(['removed', 'vcard'])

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
