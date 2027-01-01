import { useRef, useShared, useState, useT, type Json } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { mailPath, type Where } from '../shared/paths.ts'
import { saidOf, type Teller } from '../shared/act.ts'
import type { Act, Conversation, Mail, Row } from '../shared/types.ts'
import { changeOf, didWords, QUIET, type Change } from './deeds.ts'
import { useGoing } from '../shared/visit.ts'
import { useListing, type Stand } from './useListing.ts'
import type { Windows } from './windows.ts'

const UNDO_SECONDS = 8

type Done = { known?: string[]; rest?: string }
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
  stand: Stand | null
  setStand: (stand: Stand) => void
}

type Detail = { id: string; ids: string[]; files: string }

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
  const [pointed, setCurrent] = useShared('list.pointed', '')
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

export function useMailbox(view: Mail, teller: Teller, windows: Windows): Mailbox {
  const t = useT()
  const { where, openId, go, goTo, refresh, show } = useWay(view)
  const [wanted, setWanted] = useState('')
  const { rows: all, next, load, pending, changes, put, drop, stand, setStand } = useListing(view, where)
  const { passOn, ...list } = useRows(view, all, changes)
  const { rows } = list
  const beside = (step: 1 | -1): string => rows[rows.findIndex((row) => row.id === openId) + step]?.id ?? ''

  const leave = (talks: string[]) => {
    if (openId === '' || !talks.includes(openId)) return false
    const at = rows.findIndex((row) => row.id === openId)
    go(view.frame.prefs.after === 'next' ? (rows.slice(at + 1).find((row) => !talks.includes(row.id))?.id ?? '') : '')
    return true
  }
  const blocking = ({ known = [] }: Done) => {
    const [address] = known
    return address !== undefined && known.length === 1 ? { words: t('sender.stop'), run: () => teller.block(address, true) } : undefined
  }
  const offer = (deed: Deed, undo: Done) => {
    const { act, talks } = deed
    const back = async () => {
      const done = await teller.ask<{ whole?: boolean }>('post', post('/undo'), undo)
      drop(talks)
      await refresh()
      if (done?.whole === false) return t('undone.newest')
      return done !== null
    }
    const words = didWords(t, deed, view.place, talks.length)
    const note = undo.rest ? t('rest') : ''
    if (act === 'delete' || act === 'unsnooze') teller.say(saidOf({ words, note }))
    else teller.offer({ words, note, run: back, seconds: UNDO_SECONDS, quiet: QUIET.includes(act) && talks.length === 1, also: blocking(undo) })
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
    const undo = await teller.ask<Done>('post', post('/do'), { act: name, talks, messages, value, place: view.place })
    pending.current -= 1
    if (undo === null) return drop(talks)
    if (name === 'trash' && view.place === 'drafts') windows.forget(touched.map((row) => row.message))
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
  return { ...list, where, more: next !== null, loadMore: load, act, open, openFile, wanted, found: () => setWanted(''), close: () => go(''), beside, show, refresh, stand, setStand }
}

export const shownIds = (open: Conversation | null): string[] => (open?.messages ?? []).filter((message) => message.body !== null).map((message) => message.id)
