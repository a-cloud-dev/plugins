import { useCall, useEffect, useRef, useState, useT, type Json } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { mailPath, morePath, type Where } from '../shared/paths.ts'
import type { Teller } from '../shared/act.ts'
import type { Act, Conversation, Listing, Mail, Row } from '../shared/types.ts'
import { changeOf, didWords, QUIET, type Change } from './deeds.ts'
import { useGoing } from '../shared/visit.ts'

const UNDO_SECONDS = 8

type Deed = { act: Act; talks: string[]; value?: string; name?: string; messages?: string[] }

export type Mailbox = {
  where: Where
  rows: Row[]
  more: boolean
  chosen: string[]
  current: string
  setCurrent: (id: string) => void
  isLed: boolean
  lead: () => void
  choose: (ids: string[]) => void
  toggle: (id: string, range: boolean) => void
  loadMore: () => Promise<void>
  act: (deed: Deed) => Promise<void>
  open: (id: string) => void
  openFile: (id: string, file: string) => void
  wanted: string
  found: () => void
  close: () => void
  beside: (step: 1 | -1) => string
  show: (ids: string[], files: string) => Promise<void>
  refresh: () => Promise<void>
}

type Detail = { id: string; ids: string[]; files: string }
type Added = { rows: Row[]; next: string | null; key: string }

function useMore(view: Mail, where: Where) {
  const call = useCall()
  const key = `${where.place} ${where.query} ${where.unread}`
  const [added, setAdded] = useState<Added | null>(null)
  const loading = useRef(false)
  const held = added?.key === key ? added : null
  const next = held ? held.next : view.list.next
  const load = async () => {
    if (loading.current || !next) return
    loading.current = true
    const { data } = await call('get', morePath(where, next))
    loading.current = false
    if (!data) return
    const found = data as unknown as Listing
    setAdded((before) => ({ key, next: found.next, rows: [...(before?.key === key ? before.rows : []), ...found.rows] }))
  }
  const first = view.list.rows
  const known = new Set(first.map((row) => row.id))
  const rows = held ? [...first, ...held.rows.filter((row) => !known.has(row.id))] : first
  return { rows, next, load }
}

function useChanges(list: Listing) {
  const pending = useRef(0)
  const [changes, setChanges] = useState<Record<string, Change>>({})
  useEffect(() => {
    if (pending.current === 0) setChanges({})
  }, [list])
  const put = (rows: Row[], of: (row: Row) => Change) => {
    setChanges((before) => ({ ...before, ...Object.fromEntries(rows.map((row) => [row.id, { ...before[row.id], ...of(row) }])) }))
  }
  const drop = (ids: string[]) => setChanges((before) => Object.fromEntries(Object.entries(before).filter(([id]) => !ids.includes(id))))
  return { pending, changes, put, drop }
}

const rangeOf = (rows: Row[], from: string, to: string): string[] => {
  const [a, b] = [rows.findIndex((row) => row.id === from), rows.findIndex((row) => row.id === to)]
  return a < 0 || b < 0 ? [to] : rows.slice(Math.min(a, b), Math.max(a, b) + 1).map((row) => row.id)
}

const AWAY: Act[] = ['archive', 'trash', 'delete', 'spam', 'move', 'snooze', 'mute']

function useWay(view: Mail) {
  const visit = useGoing()
  const where: Where = { place: view.place, query: view.query, unread: view.unread }
  const openId = view.open?.id ?? ''
  const detail = useRef<Detail>({ id: '', ids: [], files: '' })
  const here = (open = openId, more = detail.current) => {
    const fits = more.id === open && open !== ''
    return mailPath(where, { open, show: fits ? more.ids.join(',') : '', files: fits ? more.files : '' })
  }
  const address = useRef('')
  address.current = here()
  const refresh = async () => void (await visit('get', address.current, undefined, { background: true }))
  const show = async (ids: string[], files: string) => {
    const wanted = { id: openId, ids, files: files || (detail.current.id === openId ? detail.current.files : '') }
    detail.current = wanted
    await visit('get', here(openId, wanted), undefined, { background: true })
  }
  const goTo = (open: string, ids: string[], files: string) => {
    detail.current = { id: open, ids, files }
    void visit('get', here(open))
  }
  return { where, openId, go: (open: string) => void visit('get', here(open)), goTo, refresh, show }
}

function useRows(view: Mail, all: Row[], changes: Record<string, Change>) {
  const [chosen, choose] = useState<string[]>([])
  const [pointed, setCurrent] = useState('')
  const [anchor, setAnchor] = useState('')
  const [isLed, setLed] = useState(false)
  const rows = all.flatMap((row) => (changes[row.id]?.gone ? [] : [{ ...row, ...changes[row.id] }]))
  const current = [pointed, view.open?.id].find((id) => rows.some((row) => row.id === id)) ?? rows[0]?.id ?? ''
  const toggle = (id: string, range: boolean) => {
    setAnchor(id)
    setCurrent(id)
    if (range && anchor) return choose([...new Set([...chosen, ...rangeOf(rows, anchor, id)])])
    choose(chosen.includes(id) ? chosen.filter((held) => held !== id) : [...chosen, id])
  }
  const passOn = (talks: string[]) => {
    const at = rows.findIndex((row) => row.id === current)
    const stays = (row: Row) => !talks.includes(row.id)
    const after = rows.slice(at).find(stays) ?? rows.slice(0, Math.max(at, 0)).reverse().find(stays)
    if (talks.includes(current)) setCurrent(after?.id ?? '')
    choose([])
  }
  return { rows, current, setCurrent, isLed, lead: () => setLed(true), chosen: chosen.filter((id) => rows.some((row) => row.id === id)), choose, toggle, passOn }
}

export function useMailbox(view: Mail, teller: Teller): Mailbox {
  const t = useT()
  const { where, openId, go, goTo, refresh, show } = useWay(view)
  const [wanted, setWanted] = useState('')
  const { rows: all, next, load } = useMore(view, where)
  const { pending, changes, put, drop } = useChanges(view.list)
  const { passOn, ...list } = useRows(view, all, changes)
  const { rows } = list
  const beside = (step: 1 | -1): string => rows[rows.findIndex((row) => row.id === openId) + step]?.id ?? ''

  const leave = (talks: string[]) => {
    if (openId === '' || !talks.includes(openId)) return false
    const at = rows.findIndex((row) => row.id === openId)
    go(view.frame.prefs.after === 'next' ? (rows.slice(at + 1).find((row) => !talks.includes(row.id))?.id ?? '') : '')
    return true
  }
  const offer = (deed: Deed, undo: Json) => {
    const { act, talks } = deed
    const back = async () => {
      const done = await teller.ask('post', post('/undo'), undo as object)
      drop(talks)
      await refresh()
      return done !== null
    }
    const words = didWords(t, deed, talks.length)
    if (act === 'delete' || act === 'unsnooze') teller.say(words)
    else teller.offer({ words, run: back, seconds: UNDO_SECONDS, quiet: QUIET.includes(act) && talks.length === 1 })
  }
  const act = async (deed: Deed) => {
    const { act: name, talks, value = '', messages = [] } = deed
    if (talks.length === 0) return
    const touched = all.filter((row) => talks.includes(row.id))
    const change = (row: Row) => changeOf(name, row, view.place, value)
    const goes = messages.length === 0 && (touched.some((row) => change(row).gone) || (openId !== '' && AWAY.includes(name)))
    if (messages.length === 0) put(touched, change)
    if (goes) passOn(talks)
    pending.current += 1
    const undo = await teller.ask<Json>('post', post('/do'), { act: name, talks, messages, value, place: view.place })
    pending.current -= 1
    if (undo === null) return drop(talks)
    offer(deed, undo)
    if (goes && leave(talks)) return
    if (name === 'unread' && talks.includes(openId) && view.frame.prefs.pane === 'none') return go('')
    if (pending.current === 0) await refresh()
  }
  const open = (id: string) => {
    list.setCurrent(id)
    goTo(id, rows.find((row) => row.id === id)?.hits ?? [], '')
  }
  const openFile = (id: string, file: string) => {
    list.setCurrent(id)
    setWanted(file)
    goTo(id, [file.slice(0, file.lastIndexOf('-'))], file)
  }
  return { ...list, where, more: next !== null, loadMore: load, act, open, openFile, wanted, found: () => setWanted(''), close: () => go(''), beside, show, refresh }
}

export const shownIds = (open: Conversation | null): string[] => (open?.messages ?? []).filter((message) => message.body !== null).map((message) => message.id)
