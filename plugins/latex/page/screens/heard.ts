import { UNTOLD, type Told } from './Bar.tsx'

export type Wish = { kind: 'add' | 'files' | 'rename' | 'remove' | 'none'; id: string; path: string; folder: boolean; text: string; uploads: string[] }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const fields = (value: unknown): Record<string, unknown> => (isRecord(value) ? value : {})
const words = (value: unknown): string => (typeof value === 'string' ? value : '')
const oneOf = <T extends string>(value: unknown, known: readonly T[], other: T): T => known.find((one) => one === value) ?? other

export function toldIn(data: unknown): Told {
  const given = fields(data)
  const flag = (name: 'busy' | 'undo' | 'redo' | 'auto' | 'draft' | 'halt' | 'check' | 'spelling' | 'vim' | 'losing' | 'suggesting' | 'rich') => (typeof given[name] === 'boolean' ? given[name] : UNTOLD[name])
  return {
    state: oneOf(given.state, ['saved', 'saving', 'offline', 'read', 'long', 'refused'], UNTOLD.state),
    busy: flag('busy'), undo: flag('undo'), redo: flag('redo'), auto: flag('auto'), draft: flag('draft'), halt: flag('halt'), check: flag('check'), spelling: flag('spelling'), vim: flag('vim'), losing: flag('losing'), suggesting: flag('suggesting'), rich: flag('rich'), letters: typeof given.letters === 'number' ? given.letters : UNTOLD.letters,
  }
}

export type Here = { heading: string; bold: boolean; italic: boolean; list: string }

export const NOWHERE: Here = { heading: 'text', bold: false, italic: false, list: '' }

export function hereIn(data: unknown): Here {
  const { heading, bold, italic, list } = fields(data)
  return { heading: words(heading) || 'text', bold: bold === true, italic: italic === true, list: words(list) }
}

export function wishIn(data: unknown): Wish {
  const { kind, id, path, folder, text, uploads } = fields(data)
  return {
    kind: oneOf(kind, ['add', 'files', 'rename', 'remove'], 'none'),
    id: words(id),
    path: words(path),
    folder: folder === true,
    text: words(text),
    uploads: Array.isArray(uploads) ? uploads.map(words) : [],
  }
}

export type Person = { id: string; title: string; group: boolean }

export const peopleIn = (data: unknown): Person[] => (Array.isArray(data) ? data : []).map(fields).map(({ id, title, group }) => ({ id: words(id), title: words(title), group: group === true }))

export type Note = { key: string; act: 'add' | 'change' | 'delete' | 'none'; remark: string; body: Record<string, string | number | string[]> }

export function pictureIn(data: unknown): { key: string; folder: string; upload: string } {
  const { key, folder, upload } = fields(data)
  return { key: words(key), folder: words(folder), upload: words(upload) }
}

export function packedIn(data: unknown): { key: string; id: string; away: boolean } {
  const { key, id, away } = fields(data)
  return { key: words(key), id: words(id), away: away === true }
}

export function sourceIn(data: unknown): { key: string; doi: string; typed: string } {
  const { key, doi, words: typed } = fields(data)
  return { key: words(key), doi: words(doi), typed: words(typed) }
}

export function noteIn(data: unknown): Note {
  const { key, do: act, id, ...rest } = fields(data)
  const body: Note['body'] = {}
  for (const name of ['entry', 'parent', 'body', 'put', 'quote', 'from', 'to', 'state']) {
    const value = rest[name]
    if (typeof value === 'number') body[name] = value
    else if (typeof value === 'string') body[name] = name === 'entry' || name === 'parent' ? Number(value) : value
  }
  if (Array.isArray(rest.people)) body.people = rest.people.map(words)
  return { key: words(key), act: oneOf(act, ['add', 'change', 'delete'], 'none'), remark: words(id), body }
}

export type Look = { key: string; act: 'list' | 'changes' | 'text' | 'label' | 'restore' | 'keep' | 'bring' | 'left' | 'files' | 'none'; version: string; path: string; before: number; own: boolean; label: string; text: string; after: string; more: boolean; anyway: boolean; named: boolean }

export function pastIn(data: unknown): Look {
  const { key, do: act, version, path, before, own, label, text, after, more, anyway, named } = fields(data)
  return {
    key: words(key),
    act: oneOf(act, ['list', 'changes', 'text', 'label', 'restore', 'keep', 'bring', 'left', 'files'], 'none'),
    version: words(version),
    path: words(path),
    before: typeof before === 'number' ? before : 0,
    own: own === true,
    label: words(label),
    text: words(text),
    after: words(after),
    more: more === true,
    anyway: anyway === true,
    named: named === true,
  }
}

export const partIn = (data: unknown): { text: string; isLast: boolean } => ({ text: words(fields(data).text), isLast: fields(data).is_last !== false })

const listIn = (data: unknown): unknown[] => (Array.isArray(data) ? data : [])

export const missingIn = (data: unknown): { count: number; names: string[] } => ({ count: Number(fields(data).missing) || 0, names: listIn(fields(data).names).map(String) })

export const freshIn = (data: unknown): { id: string; content: string }[] => (Array.isArray(data) ? data.map(fields).map(({ id, content }) => ({ id: String(id), content: String(content) })) : [])

export const hasWritten = (data: unknown): boolean => fields(data).wrote === true

export const isTooLong = (data: unknown): boolean => fields(data).is_too_long === true

export function newsIn(data: unknown): { words: string; undo: boolean } {
  const { words: said, undo } = fields(data)
  return { words: words(said), undo: undo === true }
}
