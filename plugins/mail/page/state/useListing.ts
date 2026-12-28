import { useCall, useEffect, useRef, useShared } from '@a-cloud/ui'
import { morePath, type Where } from '../shared/paths.ts'
import type { Listing, Mail, Row } from '../shared/types.ts'
import type { Change } from './deeds.ts'

export type Stand = { id: string; top: number }

type Changes = Record<string, Change>
export type Page = { after: string; rows: Row[]; next: string | null; touched: number }
export type Kept = { key: string; pages: Page[]; changes: Changes; stand: Stand | null }

const AGAIN = 4

const without = (changes: Changes, ids: string[]): Changes => Object.fromEntries(Object.entries(changes).filter(([id]) => !ids.includes(id)))
const joined = (before: Row[], found: Row[]): Row[] => {
  const end = found.at(-1)?.at ?? ''
  return [...found, ...before.filter((row) => row.at < end)]
}
const idsOf = (rows: Row[]) => rows.map((row) => row.id)

export const answered = (held: Kept, key: string, after: string, found: Row[]): Kept =>
  held.key === key ? { ...held, pages: held.pages.map((page) => (page.after === after ? { ...page, rows: joined(page.rows, found) } : page)), changes: without(held.changes, idsOf(found)) } : held

export function useListing(view: Mail, where: Where) {
  const call = useCall()
  const { list, open } = view
  const key = `${where.place} ${where.query} ${where.unread}`
  const blank: Kept = { key, pages: [], changes: {}, stand: null }
  const [stored, store] = useShared<Kept>('list.kept', blank)
  const loading = useRef(false)
  const pending = useRef(0)
  const deeds = useRef(0)
  const kept = stored.key === key ? stored : blank
  const change = (of: (before: Kept) => Partial<Kept>) =>
    store((held) => (held.key === key ? { ...held, ...of(held) } : held))

  const ask = async (after: string) => {
    const { data } = await call('get', morePath(where, after))
    return data ? (data as unknown as Listing) : null
  }
  const askAgain = async ({ after }: Page) => {
    const asked = deeds.current
    const found = await ask(after)
    if (!found || pending.current > 0 || asked !== deeds.current) return
    store((held) => answered(held, key, after, found.rows))
  }
  useEffect(() => {
    store((held) => (held.key === key ? held : blank))
    if (pending.current > 0) return
    change(({ changes }) => ({ changes: without(changes, idsOf(list.rows)) }))
    const touched = kept.pages.filter((page) => page.touched > 0).sort((a, b) => b.touched - a.touched)
    for (const page of touched.slice(0, AGAIN)) void askAgain(page)
  }, [list, key])

  const put = (rows: Row[], of: (row: Row) => Change) => {
    deeds.current += 1
    const ids = idsOf(rows)
    const touched = deeds.current
    change(({ pages, changes }) => ({
      pages: pages.map((page) => (page.rows.some((row) => ids.includes(row.id)) ? { ...page, touched } : page)),
      changes: { ...changes, ...Object.fromEntries(rows.map((row) => [row.id, { ...changes[row.id], ...of(row) }])) },
    }))
  }
  const drop = (ids: string[]) => change(({ changes }) => ({ changes: without(changes, ids) }))

  const all = [...list.rows, ...kept.pages.flatMap((page) => page.rows)]
  const at = new Map(all.toReversed().map((row, back) => [row.id, all.length - 1 - back]))
  const rows = all.filter((row, place) => at.get(row.id) === place)
  const opened = rows.find((row) => row.id === open?.id)
  useEffect(() => {
    if (opened) put([opened], () => ({ unread: false }))
  }, [opened?.id])

  const last = kept.pages.at(-1)
  const next = last ? last.next : list.next
  const load = async () => {
    if (loading.current || !next) return
    loading.current = true
    const found = await ask(next)
    loading.current = false
    if (found) change(({ pages, changes }) => ({ pages: [...pages, { ...found, after: next, touched: 0 }], changes: without(changes, idsOf(found.rows)) }))
  }
  const loaded = last?.rows ?? list.rows
  const earlier = new Set(idsOf(all.slice(0, all.length - loaded.length)))
  const isStill = next !== null && loaded.every((row) => earlier.has(row.id))
  useEffect(() => {
    if (isStill) void load()
  }, [key, next, isStill])
  return { rows, next, load, pending, changes: kept.changes, put, drop, stand: kept.stand, setStand: (stand: Stand) => change(() => ({ stand })) }
}
