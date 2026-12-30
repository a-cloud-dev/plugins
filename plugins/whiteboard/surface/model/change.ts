import { isRecord, idOf, numberOf, parsed, patchOf, slim, textOf, thingOf } from './check.ts'
import { LONGEST_THING, MOST_POINTS, round, thinned, type Json, type Patch, type Plain, type Thing } from './thing.ts'

const LONGEST_POINTS = 40_000

export type Change = { readonly kind: 'new'; readonly thing: Thing } | { readonly kind: 'set'; readonly patch: Patch } | { readonly kind: 'del' }
export type Changes = ReadonlyMap<string, Change>
export type Mark = { readonly version: string; readonly upto: number }
export type Step =
  | { readonly kind: 'changes'; readonly changes: Changes }
  | { readonly kind: 'begin'; readonly version: string }
  | { readonly kind: 'mark'; readonly mark: Mark }
  | { readonly kind: 'meta'; readonly patch: Plain }

export function after(thing: Thing | undefined, change: Change | undefined): Thing | undefined {
  if (!change) return thing
  if (change.kind === 'new') return change.thing
  if (change.kind === 'del') return undefined
  return thing && { ...thing, ...change.patch }
}

export function joined(first: Change | undefined, second: Change): Change {
  if (!first || second.kind !== 'set') return second
  if (first.kind === 'del') return first
  if (first.kind === 'new') return { kind: 'new', thing: { ...first.thing, ...second.patch } }
  return { kind: 'set', patch: { ...first.patch, ...second.patch } }
}

const size = (text: string): number => new TextEncoder().encode(text).length

function fewer(points: readonly number[], most = MOST_POINTS): readonly number[] {
  const less = thinned(points, most).map(round)
  return size(JSON.stringify(less)) <= LONGEST_POINTS ? less : fewer(points, most / 2)
}

const spare = <Part extends Patch>(part: Part): Part => (part.points ? { ...part, points: fewer(part.points) } : part)

function fitting(thing: Thing): string {
  const whole = JSON.stringify(slim(spare(thing)))
  if (size(whole) <= LONGEST_THING) return whole
  const less = thingOf({ ...slim(spare(thing)), more: {} })
  return less ? JSON.stringify(slim(less)) : whole
}

function written(id: string, change: Change): string {
  if (change.kind === 'new') return `{"n":${fitting(change.thing)}}`
  return JSON.stringify(change.kind === 'del' ? { d: id } : { i: id, p: spare(change.patch) })
}

export type Packed = { readonly text: string; readonly changes: Changes }

export function packed(changes: Changes, most: number): Packed {
  const parts: string[] = []
  const taken = new Map<string, Change>()
  let used = 10
  for (const [id, change] of changes) {
    const part = written(id, change)
    const length = size(part) + 1
    if (taken.size > 0 && used + length > most) break
    parts.push(part)
    taken.set(id, change)
    used += length
  }
  return { text: `{"c":[${parts.join(',')}]}`, changes: taken }
}

export const beginText = (version: string): string => JSON.stringify({ b: version })
export const markText = ({ version, upto }: Mark): string => JSON.stringify({ k: version, u: upto })
export const metaText = (patch: Plain): string => JSON.stringify({ m: patch })

function changeOf(value: Record<string, unknown>): [string, Change] | null {
  if ('n' in value) {
    const thing = thingOf(value.n)
    return thing && [thing.id, { kind: 'new', thing }]
  }
  const gone = idOf(value.d)
  if (gone) return [gone, { kind: 'del' }]
  const id = idOf(value.i)
  return id ? [id, { kind: 'set', patch: patchOf(value.p) }] : null
}

const isJsonRecord = (value: unknown): value is Record<string, Json> => isRecord(value)

export function stepOf(text: string): Step | null {
  const value = parsed(text)
  if (!isRecord(value)) return null
  if (typeof value.b === 'string') return { kind: 'begin', version: textOf(value.b, 200) }
  if (typeof value.k === 'string') return { kind: 'mark', mark: { version: textOf(value.k, 200), upto: numberOf(value.u, 0, Number.MAX_SAFE_INTEGER) } }
  if (isJsonRecord(value.m)) return { kind: 'meta', patch: value.m }
  if (!Array.isArray(value.c)) return null
  const changes = new Map<string, Change>()
  for (const part of value.c) {
    const change = isRecord(part) ? changeOf(part) : null
    if (change) changes.set(change[0], joined(changes.get(change[0]), change[1]))
  }
  return { kind: 'changes', changes }
}
