import { expect, test } from 'vitest'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'
import { SPOTS } from './shared/places.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const ACTS = ['archive', 'trash', 'delete', 'spam', 'inbox', 'read', 'unread', 'star', 'unstar', 'label', 'category', 'move', 'mute', 'unmute', 'important', 'unimportant', 'snooze', 'unsnooze']
const places = SPOTS.map((spot) => spot.place)

const FAMILIES: Record<string, string[]> = {
  'act.': ACTS.filter((act) => act !== 'category'),
  'ask.': ['subject', 'subject.why', 'file', 'file.why'],
  'compose.': ['new', 'reply', 'forward', 'draft'],
  'colour.': ['blue', 'teal', 'green', 'amber', 'orange', 'red', 'pink', 'violet', 'indigo', 'gray'],
  'did.': [...ACTS, 'unlabel', 'labels', 'discard'].flatMap((act) => [`${act}.one`, `${act}.more`]),
  'domains.': ['key', 'old_key', 'senders', 'policy'].flatMap((kind) => [kind, `${kind}.why`, `${kind}.wrong`]).concat('unknown', 'there', 'other', 'missing', 'key.ask', 'key.then', 'exposed.ask', 'exposed.then'),
  'draft.': ['dirty', 'saving', 'saved'],
  'empty.': [...places, 'label', 'folder', 'fresh'].flatMap((place) => [place, `${place}.body`]),
  'empty.now.': ['spam', 'trash'],
  'filter.': ['read', 'star', 'never_spam'],
  'import.': ['stopped', 'full'],
  'import.to.': ['archive', 'inbox'],
  'invitation.': ['yes', 'maybe', 'no'],
  'leave.': ['waiting', 'done'],
  'place.': places,
  'category.': ['primary', 'promotions', 'social', 'updates', 'forums'],
  'pref.after.': ['list', 'next'],
  'pref.density.': ['roomy', 'normal', 'compact'],
  'pref.notices.': ['main', 'all', 'none'],
  'pref.layout.': ['tabs', 'priority', 'unread', 'starred'],
  'pref.pane.': ['none', 'right', 'below'],
  'search.time.': ['7d', '1m', '6m', '1y', 'dates'],
  'tabs.': ['general', 'writing', 'labels', 'filters', 'accounts'],
}

const COUNTED = ['group', 'everything.done', 'filter.applied', 'hidden', 'import.added', 'import.known', 'import.broken', 'box.copying', 'box.skipped', 'messages', 'pictures', 'kept', 'on.way', 'stuck', 'subs.count'].flatMap((key) => [`${key}.one`, `${key}.more`])
const KEYS = ['go', 'list', 'act', 'all', 'none', 'read', 'unread', 'starred', 'unstarred'].map((end) => `keys.${end}`)

const sources = import.meta.glob(['./**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts', '!./generated.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(sources).join('\n')
const calls = [...source.matchAll(/(?<![\w.])t\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].map((found) => found[1] ?? '')
const plain = calls.filter((call) => !call.includes('===')).flatMap((call) => [...call.matchAll(/'([\w.]+)'/g)].map((found) => found[1] ?? ''))
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))

test('both languages have the same texts', () => {
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page asks for', (_, texts) => {
  const missing = [...plain, ...composed, ...COUNTED, ...KEYS].filter((key) => !(key in texts))
  expect(missing).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = [...source.matchAll(/t\(`([a-z][\w.]*\.)\$\{/g)].map((found) => found[1] ?? '')
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES))).toEqual([])
})

test('no text is left over', () => {
  const used = new Set([...plain, ...composed, ...COUNTED, ...KEYS])
  const inTernaries = [...source.matchAll(/'([a-z]+(?:\.[a-z_]+)*)'/g)].map((found) => found[1] ?? '')
  expect(Object.keys(en).filter((key) => !used.has(key) && !inTernaries.includes(key))).toEqual([])
})
