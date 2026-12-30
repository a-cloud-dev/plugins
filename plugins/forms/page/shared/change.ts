import type { Head, Item } from './types.ts'

export type Doc = { head: Head; items: Item[] }
export type Change = { head: Partial<Head> | null; put: Item[]; gone: string[]; order: string[] | null }

const same = (one: unknown, other: unknown): boolean => one === other || JSON.stringify(one) === JSON.stringify(other)
function changed(before: Head, after: Head): Partial<Head> | null {
  const parts = Object.entries(after).filter(([name, value]) => Object.entries(before).every(([held, old]) => held !== name || old !== value))
  return parts.length === 0 ? null : Object.fromEntries(parts)
}

const idsOf = (items: Item[]): string[] => items.map(({ id }) => id)

export function diff(before: Doc, after: Doc): Change {
  const held = new Map(before.items.map((item) => [item.id, item]))
  const kept = new Set(idsOf(after.items))
  const put = after.items.filter((item) => !same(held.get(item.id), item))
  const gone = idsOf(before.items).filter((id) => !kept.has(id))
  const isMoved = !same(idsOf(before.items).filter((id) => kept.has(id)), idsOf(after.items))
  return { head: changed(before.head, after.head), put, gone, order: isMoved ? idsOf(after.items) : null }
}

export const isNothing = ({ head, put, gone, order }: Change): boolean => head === null && put.length === 0 && gone.length === 0 && order === null

function placed(order: string[], before: string[]): string[] {
  const all = [...order]
  let place = 0
  for (const id of before) {
    const at = all.indexOf(id)
    if (at < 0) all.splice(place++, 0, id)
    else place = at + 1
  }
  return all
}

export function apply(doc: Doc, change: Change): Doc {
  const held = new Map(doc.items.map((item) => [item.id, item]))
  const ordered = new Set(change.order ?? [])
  for (const item of change.put) if (held.has(item.id) || ordered.has(item.id)) held.set(item.id, item)
  for (const id of change.gone) held.delete(id)
  const before = idsOf(doc.items).filter((id) => held.has(id))
  const wanted = [...new Set(change.order ?? before)].filter((id) => held.has(id))
  const items = placed(wanted, before).flatMap((id) => held.get(id) ?? [])
  return { head: { ...doc.head, ...change.head }, items }
}
