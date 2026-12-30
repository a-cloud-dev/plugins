import { useEffect, useRef, useState } from 'react'
import { pathOf } from '../../page/shared/rooms.ts'
import { bindsNew } from '../sealed/begun.ts'
import { draftAt, FIRST_MS, reasonOf, refusedBy } from '../sealed/calls.ts'
import { homeOf } from '../sealed/content.ts'
import { Memory } from '../sealed/memory.ts'
import { keep } from '../sealed/shelf.ts'
import { useLink } from './context.ts'
import { newKey } from './link.ts'
import type { Linked } from './useWriting.ts'

export type Letter = { text: string; files: (() => Promise<string>)[]; linked: Linked; level: string }

export function useBeginning(words: string) {
  const { begins, data, call, tell, t, sealed: { store, gate, me } } = useLink()
  const isSealed = begins?.sealed === true
  const [isBusy, setBusy] = useState(false)
  const [held, hold] = useState<(Letter & { to: string; after: number }) | null>(null)
  const to = begins?.people.join() ?? ''
  const keys = useRef(new Map<string, string>())
  useEffect(() => {
    if (begins) tell('written', words)
  }, [begins === null, words])
  useEffect(() => {
    if (begins === null || held === null) return
    if (held.to !== to) return hold(null)
    if (begins.look === 'asking' || (begins.look === 'failed' && begins.tries <= held.after)) return
    hold(null)
    if (begins.look === 'known') void deliver(held)
    else tell('say', t('people.unmet'))
  }, [begins?.look, begins?.tries, to])
  const keyOf = (what: string): string => {
    const key = keys.current.get(what) ?? newKey()
    keys.current.set(what, key)
    return key
  }
  const roomOf = async (): Promise<{ room: string; reason: string }> => {
    if (data.room !== '') return { room: data.room, reason: '' }
    const wanted = { people: begins?.people ?? [], name: begins?.name ?? '', sealed: isSealed }
    const { ok, value, reason } = await call('/talk', { ...wanted, key: keyOf(JSON.stringify(wanted)) })
    return { room: ok ? (value?.go?.split('/')[2] ?? '') : '', reason }
  }
  const tried = (work: Promise<unknown>) => work.then(() => ({ ok: true, reason: '' }), (error: unknown) => ({ ok: false, reason: reasonOf(error, t) }))
  const waits = async (room: string, text: string) => {
    const [id = ''] = begins?.people ?? []
    await bindsNew(new Memory(store), room, { person: `@${id}:${homeOf(me)}`, name: begins?.names[0] ?? '' })
    await keep(store, draftAt(room), { text, goesUntil: Date.now() + FIRST_MS })
  }
  const opens = async (room: string, { text, files, linked, level }: Letter) => {
    if (!(await gate.lets(room))) return { ok: false, reason: t(refusedBy(gate, room)) }
    const carried = await Promise.all(files.map((brings) => brings())).catch(() => null)
    if (carried === null) return { ok: false, reason: t('write.uploadFailed') }
    return call(`/c/${room}/say`, { text, thread: null, quote: null, everywhere: false, level, key: keyOf(JSON.stringify([room, text, carried, linked])), ...linked }, carried)
  }
  const deliver = async ({ text, files, linked, level }: Letter) => {
    if (isSealed && (files.length > 0 || text.startsWith('/'))) return tell('say', t(files.length > 0 ? 'sealed.noFiles' : 'sealed.noCommand'))
    setBusy(true)
    const kept = isSealed ? await tried(store.keys(draftAt(''))) : { ok: true, reason: '' }
    const { room, reason } = kept.ok ? await roomOf() : { room: '', reason: kept.reason }
    const said = room === '' ? { ok: false, reason } : isSealed ? await tried(waits(room, text)) : await opens(room, { text, files, linked, level })
    if (said.ok) {
      tell('written', '')
      return tell('go', pathOf(room))
    }
    setBusy(false)
    tell('say', said.reason)
  }
  if (begins === null) return null
  const send = (letter: Letter) => {
    if (begins.people.length === 0) return tell('say', t('problem.nobody'))
    if (begins.look === 'known') return void deliver(letter)
    hold({ ...letter, to, after: begins.look === 'failed' ? begins.tries : begins.tries - 1 })
    if (begins.look === 'failed') tell('lookup')
  }
  return { isReady: !isBusy && held === null, send }
}
