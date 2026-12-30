import { expect, test } from 'vitest'
import { de } from './texts/de/index.ts'
import { en } from './texts/en/index.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const KINDS_ASKED = ['short', 'long', 'one', 'many', 'drop', 'scale', 'stars', 'grid', 'number', 'date', 'time', 'address', 'file', 'text', 'picture', 'section']
const FAMILIES: Record<string, string[]> = {
  'kind.': [...KINDS_ASKED, 'text.title', 'picture.title', 'section.title'],
  'state.': ['draft', 'open', 'closed', 'draft.told', 'open.told', 'closed.told'],
  'brand.': ['standard', 'plain', 'is_standard'],
  'design.': ['sea', 'hills', 'dunes', 'dusk', 'tiles', 'confetti', 'sun', 'lines'],
  'decision.': ['waiting', 'asked', 'yes', 'no'],
  'step.': ['yes', 'no', 'ask', 'reply'],
  'look.': ['logo', 'picture', 'logo.away', 'picture.away'],
  'role.': ['view', 'answers', 'edit', 'both'],
  'starter.': ['blank', 'feedback', 'registration', 'order', 'request', 'quiz'],
  'check.like.': ['any', 'mail', 'link', 'phone', 'digits', 'letters', 'has', 'mask'],
  'check.day.': ['low', 'high'],
  'check.': ['letters.low', 'letters.high', 'count.low', 'count.high', 'number.low', 'number.high'],
  'letters.': [],
  'count.': [],
  'quiz.rights.': ['day', 'hint'],
  'colour.': ['gray', 'amber', 'indigo', 'green', 'blue', 'red', 'violet', 'orange', 'teal', 'pink'],
  'wrong.': ['needed', 'needed.rows', 'long', 'number', 'whole', 'low', 'high', 'letters.low', 'letters.high', 'count.low', 'count.high', 'day.low', 'day.high', 'mail', 'link', 'phone', 'digits', 'letters', 'has', 'mask', 'place'],
}

const WORDS = new Set(['reply', 'ask', 'no', 'yes', 'waiting', 'share', 'open', 'list', 'stars', 'picture', 'date', 'saving', 'one', 'mail', 'scale', 'any', 'day', 'hint', 'datetime', 'full', 'both', 'edit', 'answers'])

const sources = import.meta.glob(['./**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(sources).join('\n')

const calls = [...source.matchAll(/\b(?:t|fill)\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].map((found) => found[1] ?? '')
const plain = calls.flatMap((call) => [...call.matchAll(/'([\w.]+)'/g)].map((found) => found[1] ?? ''))
const counted = [...source.matchAll(/\bmany\('([\w.]+)'/g)].flatMap((found) => [found[1] ?? '', `${found[1]}.one`])
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))

test('both languages have the same texts', () => {
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page asks for', (_, texts) => {
  const missing = [...plain, ...counted, ...composed].filter((key) => !(key in texts) && !WORDS.has(key))
  expect(missing).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = [...source.matchAll(/`([a-z][\w.]*\.)\$\{/g)].map((found) => found[1] ?? '')
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES))).toEqual([])
})
