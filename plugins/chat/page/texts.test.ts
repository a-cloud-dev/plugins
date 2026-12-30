import { KNOWN } from './shared/act.ts'
import { expect, test } from 'vitest'
import { inPage } from './reached.ts'
import { talk as de } from './texts/de.talk.ts'
import { en as ofPage } from './texts/en.ts'
import { talk as en } from './texts/en.talk.ts'
import { COMMANDS } from './shared/suggest.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const FAMILIES: Record<string, string[]> = {
  'people.why.': ['nobody', 'several', 'failed'],
  'activity.here.': ['mention', 'answer', 'reaction'],
  'activity.did.': ['mention', 'answer', 'reaction', 'call'],
  'activity.only.': ['mention', 'answer', 'reaction', 'call'],
  'calls.only.': ['all', 'in', 'out', 'missed'],
  'calls.way.': ['in', 'out', 'missed', 'declined'],
  'command.': [...COMMANDS],
  'event.': ['renamed', 'sealed', 'topic', 'joined', 'invited', 'left', 'removed', 'banned', 'newDevice'],
  'fold.': ['joined', 'invited', 'invitedMany', 'left', 'removed', 'removedMany'],
  'level.': ['important', 'urgent', 'announcement'],
  'later.': ['open', 'archived', 'done'],
  'later.none.': ['open', 'archived', 'done'],
  'meeting.repeat.': ['never', 'daily', 'workdays', 'weekly', 'monthly'],
  'nav.': ['chat', 'teams'],
  'notify.': ['everything', 'mentions', 'nothing'],
  'panel.': ['members', 'pins', 'about'],
  'presence.': ['available', 'busy', 'dnd', 'back', 'away', 'offline', 'call'],
  'rail.': ['starred', 'others', 'chats'],
  'rail.empty.': ['chat', 'teams'],
  'rail.only.': ['unread', 'meetings', 'muted'],
  'remind.': ['in20', 'in60', 'in180', 'tomorrow', 'monday'],
  'role.': ['admin', 'moderator'],
  'sealed.doubt.': ['many', 'alone', 'other', 'same', 'namesake'].flatMap((why) => [why, `${why}.about`]).concat('other.yes', 'same.yes', 'namesake.yes'),
  'sealed.mark.': ['nobody', 'open', 'restored', 'repeated'],
  'sealed.why.': ['unavailable', 'emptied', 'ended', 'full', 'damaged', 'newer', 'offline', 'wrongKey', 'absent', 'otherIdentity', 'otherPerson', 'stranger', 'library', 'voidKey', 'noFile'],
  'search.': ['has:file', 'has:link', 'has:pin', 'is:saved', 'is:thread'],
  'search.since.': ['any', 'today', 'week', 'month'],
  'status.preset.': ['meeting', 'commuting', 'sick', 'holiday', 'remote'],
  'status.until.': ['never', 'half', 'hour', 'four', 'today', 'week'],
  'week.': ['work', 'week', 'day', 'list'],
  'write.': ['bold', 'italic', 'strike', 'code', 'bullet', 'number', 'quote'],
  'team.sure.': ['leave', 'dissolve'],
}

const WORDS = new Set(['any', 'member', 'archived', 'done', 'open', 'never', 'direct', 'rung', 'declined', 'available', 'offline', 'chat', 'reaction', 'call', 'join', 'leave', 'dissolve', 'channel', 'waits', 'stranger', 'opening', 'ready'])

const page = import.meta.glob(['./**/*.{ts,tsx}', '../surface/**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts', '!./**/*.test.tsx'], { query: '?raw', import: 'default', eager: true })
const server = import.meta.glob(['../src/**/*.rs'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(page).join('\n')
const backend = Object.values(server).join('\n')

const noted = Object.entries(server).filter(([file]) => !file.endsWith('/commands.rs')).flatMap(([, text]) => [...text.matchAll(/"(note\.\w+)"/g)].map((found) => found[1] ?? ''))

const calls = [...source.matchAll(/\bt\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].map((found) => found[1] ?? '')
const plain = calls.flatMap((call) => [...call.matchAll(/'([a-zA-Z][\w.]+)'/g)].map((found) => found[1] ?? ''))
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))
const reasons = [...new Set([...backend.matchAll(/"problem\.(\w+)"/g)].map((found) => found[1] ?? ''))]
const told = [...backend.matchAll(/"((?:problem|note)\.\w+)"/g)].map((found) => found[1] ?? '')
const listed = [...source.matchAll(/'((?:keys|write|thread|message|save|pin|unread|unreads|remind|quote|feed|call|fold)\.\w+)'/g)].map((found) => found[1] ?? '')

test('both languages have the same texts and none is empty', () => {
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
  expect([...Object.values(en), ...Object.values(de)].filter((text) => text.trim() === '')).toEqual([])
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page and the server ask for', (_, texts) => {
  const missing = [...plain, ...composed, ...told, ...listed].filter((key) => !(key in texts) && !WORDS.has(key))
  expect([...new Set(missing)]).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = [...source.matchAll(/`([a-z][\w.]*\.)\$\{/g)].map((found) => found[1] ?? '')
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES) && start !== 'problem.' && !start.startsWith('m.'))).toEqual([])
})

test('every family is asked for somewhere', () => {
  expect(Object.keys(FAMILIES).filter((start) => !source.includes(`\`${start}\${`))).toEqual([])
})

test('no text waits unused', () => {
  const used = new Set([...plain, ...composed, ...told, ...listed, ...[...source.matchAll(/'([a-z]\w*(?:\.\w+)*)'/g)].map((found) => found[1] ?? '')])
  expect(Object.keys(en).filter((key) => !used.has(key))).toEqual([])
})

test('the page tells every reason the server gives', () => {
  expect(reasons.filter((name) => !KNOWN.includes(name))).toEqual([])
})

const reached = inPage(page)
const families = Object.keys(FAMILIES).filter((start) => reached.includes(`\`${start}\${`))
const isComposed = (key: string) => families.some((start) => key.startsWith(start) && FAMILIES[start]?.includes(key.slice(start.length)) === true)
const isSaidByPage = (key: string) => reached.includes(`'${key}'`) || key.startsWith('problem.') || noted.includes(key) || isComposed(key)

test('the page carries no text that only the talk surface says', () => {
  expect(noted.length).toBeGreaterThan(0)
  expect(Object.keys(ofPage).filter((key) => !isSaidByPage(key))).toEqual([])
})

test('the page finds every text it says', () => {
  expect(Object.keys(en).filter((key) => !(key in ofPage) && isSaidByPage(key))).toEqual([])
})
