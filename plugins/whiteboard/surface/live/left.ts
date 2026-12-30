import type { Board } from '../model/board.ts'
import { after, joined, packed, stepOf, type Change, type Changes } from '../model/change.ts'
import { isRecord, parsed, textOf } from '../model/check.ts'
import { byPlace } from '../model/order.ts'
import type { Thing } from '../model/thing.ts'
import { BATCH } from './roles.ts'

export type Left = { readonly batch: string; readonly flying: Changes; readonly waiting: Changes }
export const NOTHING: Left = { batch: '', flying: new Map(), waiting: new Map() }
const MOST_CARRIED = 500_000
const REFUSED_MS = 60_000

export const isLeft = ({ flying, waiting }: Left): boolean => flying.size + waiting.size > 0

function together(first: Changes, second: Changes): Changes {
  const all = new Map(first)
  for (const [id, change] of second) all.set(id, joined(all.get(id), change))
  return all
}

export class Refused {
  private changes: Changes = new Map()
  private at = 0

  add(changes: Changes): void {
    this.changes = together(this.fresh, changes)
    this.at = Date.now()
  }

  get fresh(): Changes {
    return Date.now() - this.at < REFUSED_MS ? this.changes : NOTHING.waiting
  }

  clear(): void {
    this.changes = new Map()
  }
}

export function leftOf(board: Board, batch: string, before: Changes): Left {
  if (before.size > 0) return { ...NOTHING, waiting: together(together(before, board.sent), board.rest()) }
  return { batch: board.sent.size > 0 ? batch : '', flying: board.sent, waiting: new Map(board.rest()) }
}

export function withLeft(things: readonly Thing[], { flying, waiting }: Left): Thing[] {
  const all = new Map(things.map((thing) => [thing.id, thing]))
  for (const [id, change] of [...flying, ...waiting]) {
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

export function carriedText({ batch, flying, waiting }: Left): string | null {
  const text = JSON.stringify({ batch, flying: textsOf(flying), waiting: textsOf(waiting) })
  return text.length > MOST_CARRIED ? null : text
}

export function carriedOf(data: unknown): Left {
  const held = typeof data === 'string' ? parsed(data) : null
  return isRecord(held) ? { batch: textOf(held.batch, 60), flying: changesOf(held.flying), waiting: changesOf(held.waiting) } : NOTHING
}
