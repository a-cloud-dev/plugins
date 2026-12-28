import { useEffect, useRef, useState } from 'react'
import { pathOf } from '../../page/shared/rooms.ts'
import { useLink } from './context.ts'
import { newKey } from './link.ts'

export type Letter = { text: string; files: string[]; level: string }

export function useBeginning(words: string) {
  const { begins, data, call, tell, t } = useLink()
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
    const wanted = { people: begins?.people ?? [], name: begins?.name ?? '' }
    const { ok, value, reason } = await call('/talk', { ...wanted, key: keyOf(JSON.stringify(wanted)) })
    return { room: ok ? (value?.go?.split('/')[2] ?? '') : '', reason }
  }
  const deliver = async ({ text, files, level }: Letter) => {
    setBusy(true)
    const { room, reason } = await roomOf()
    const said = room === '' ? { ok: false, reason } : await call(`/c/${room}/say`, { text, thread: null, quote: null, everywhere: false, level, key: keyOf(JSON.stringify([room, text, files])) }, files)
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
