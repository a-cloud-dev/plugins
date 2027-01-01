import { adding, type Board } from '../model/board.ts'
import { after, joined, packed, stepOf, type Change, type Changes } from '../model/change.ts'
import { isRecord, parsed, textOf } from '../model/check.ts'
import { byPlace } from '../model/order.ts'
import type { Thing } from '../model/thing.ts'
import { BATCH } from './roles.ts'

export type Bundle = { readonly batch: string; readonly changes: Changes }
export type Left = readonly Bundle[]
export type Carried = { readonly left: Left; readonly seen: readonly Thing[] }
export const NOTHING: Left = []
const NONE: Changes = new Map()
const MOST_CARRIED = 500_000
const MOST_BUNDLES = 100
const REFUSED_MS = 60_000

export const isLeft = (left: Left): boolean => left.some(({ changes }) => changes.size > 0)

export class Refused {
  private changes: Changes = NONE
  private at = 0

  add(changes: Changes): void {
    const all = new Map(this.fresh)
    for (const [id, change] of changes) all.set(id, joined(all.get(id), change))
    this.changes = all
    this.at = Date.now()
  }

  get fresh(): Changes {
    return Date.now() - this.at < REFUSED_MS ? this.changes : NONE
  }

  clear(): void {
    this.changes = NONE
  }
}

export function leftOf(board: Board, batch: string, before: Changes): Left {
  const all = [{ batch: '', changes: before }, { batch, changes: board.sent }, { batch: '', changes: new Map(board.rest()) }]
  return all.filter(({ changes }) => changes.size > 0)
}

export function withLeft(things: readonly Thing[], left: Left): Thing[] {
  const all = new Map(things.map((thing) => [thing.id, thing]))
  for (const [id, change] of left.flatMap(({ changes }) => [...changes])) {
    const thing = after(all.get(id), change)
    if (thing) all.set(id, thing)
    else all.delete(id)
  }
  return [...all.values()].sort(byPlace)
}

export function put(board: Board, changes: Changes): void {
  const fits = ([id, { kind }]: readonly [string, Change]): boolean => (kind === 'new') !== (board.get(id) !== undefined)
  board.change(new Map([...changes].filter(fits)))
}

function textsOf(changes: Changes): string[] {
  const texts: string[] = []
  let rest = changes
  while (rest.size > 0) {
    const { text, changes: taken } = packed(rest, BATCH)
    texts.push(text)
    rest = new Map([...rest].filter(([id]) => !taken.has(id)))
  }
  return texts
}

function changesOf(texts: unknown): Changes {
  const steps = Array.isArray(texts) ? texts.flatMap((text) => (typeof text === 'string' ? (stepOf(text) ?? []) : [])) : []
  return new Map(steps.flatMap((step) => (step.kind === 'changes' ? [...step.changes] : [])))
}

export function carriedText(left: Left, whole: readonly Thing[]): string | null {
  const touched = new Set(left.flatMap(({ changes }) => [...changes].flatMap(([id, { kind }]) => (kind === 'set' ? [id] : []))))
  const seen = whole.filter(({ id }) => touched.has(id))
  const text = JSON.stringify({ left: left.map(({ batch, changes }) => ({ batch, texts: textsOf(changes) })), seen: textsOf(adding(seen)) })
  return text.length > MOST_CARRIED ? null : text
}

function heldIn(text: unknown): Carried {
  const held = typeof text === 'string' ? parsed(text) : null
  if (!isRecord(held) || !Array.isArray(held.left)) return { left: NOTHING, seen: [] }
  const left = held.left.slice(0, MOST_BUNDLES).flatMap((one: unknown) => (isRecord(one) ? [{ batch: textOf(one.batch, 60), changes: changesOf(one.texts) }] : []))
  return { left, seen: [...changesOf(held.seen).values()].flatMap((change) => (change.kind === 'new' ? [change.thing] : [])) }
}

export function carriedOf(data: unknown): Carried {
  const all = (Array.isArray(data) ? data : [data]).map(heldIn)
  const seen = new Map(all.flatMap((one) => one.seen).map((thing) => [thing.id, thing]))
  return { left: all.flatMap(({ left }) => left), seen: [...seen.values()] }
}
