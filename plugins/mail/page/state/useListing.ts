import { useCall, useEffect, useRef, useShared } from '@a-cloud/ui'
import { morePath, type Where } from '../shared/paths.ts'
import type { Listing, Mail, Row } from '../shared/types.ts'
import type { Change } from './deeds.ts'

export type Stand = { id: string; top: number }

type Changes = Record<string, Change>
type Kept = { key: string; rows: Row[]; next: string | null; isLonger: boolean; changes: Changes; stand: Stand | null }

const without = (changes: Changes, ids: string[]): Changes => Object.fromEntries(Object.entries(changes).filter(([id]) => !ids.includes(id)))
const idsOf = (rows: Row[]) => rows.map((row) => row.id)

export function useListing(view: Mail, where: Where) {
  const call = useCall()
  const { list, open } = view
  const key = `${where.place} ${where.query} ${where.unread}`
  const blank: Kept = { key, rows: [], next: null, isLonger: false, changes: {}, stand: null }
  const [stored, store] = useShared<Kept>('list.kept', blank)
  const loading = useRef(false)
  const pending = useRef(0)
  const kept = stored.key === key ? stored : blank
  const change = (of: (before: Kept) => Partial<Kept>) =>
    store((held) => {
      const before = held.key === key ? held : blank
      return { ...before, ...of(before) }
    })

  useEffect(() => {
    change(({ changes }) => (pending.current === 0 ? { changes: without(changes, idsOf(list.rows)) } : {}))
  }, [list, key])

  const put = (rows: Row[], of: (row: Row) => Change) =>
    change(({ changes }) => ({ changes: { ...changes, ...Object.fromEntries(rows.map((row) => [row.id, { ...changes[row.id], ...of(row) }])) } }))
  const drop = (ids: string[]) => change(({ changes }) => ({ changes: without(changes, ids) }))

  const first = new Set(idsOf(list.rows))
  const rows = [...list.rows, ...kept.rows.filter((row) => !first.has(row.id))]
  const opened = rows.find((row) => row.id === open?.id)
  useEffect(() => {
    if (opened) put([opened], () => ({ unread: false }))
  }, [opened?.id])

  const next = kept.isLonger ? kept.next : list.next
  const load = async () => {
    if (loading.current || !next) return
    loading.current = true
    const { data } = await call('get', morePath(where, next))
    loading.current = false
    if (!data) return
    const found = data as unknown as Listing
    change((before) => ({ next: found.next, isLonger: true, rows: [...before.rows, ...found.rows], changes: without(before.changes, idsOf(found.rows)) }))
  }
  return { rows, next, load, pending, changes: kept.changes, put, drop, stand: kept.stand, setStand: (stand: Stand) => change(() => ({ stand })) }
}
