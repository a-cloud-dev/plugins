import { useEffect, useRef, useState } from 'react'
import { dayOf, whenOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { reasonOf } from '../sealed/calls.ts'
import { Finder, SOUGHT, type Found } from '../sealed/finding.ts'
import { useLink } from './context.ts'
import { Icon, Tool } from './icons.tsx'
import { RELAYED } from './keys.ts'

const SEEK = 'seek'
const WAIT_MS = 150

export function useSought() {
  const { data } = useLink()
  const [query, setQuery] = useState<string | null>(null)
  useEffect(() => {
    if (!data.encrypted) return
    const heard = (event: Event) => {
      if (!(event instanceof CustomEvent)) return
      if (event.type === SOUGHT) setQuery(String(event.detail))
      else if (event.detail === SEEK) setQuery((before) => before ?? '')
    }
    addEventListener(SOUGHT, heard)
    addEventListener(RELAYED, heard)
    return () => {
      removeEventListener(SOUGHT, heard)
      removeEventListener(RELAYED, heard)
    }
  }, [data.encrypted])
  return { query, setQuery }
}

function useFinder() {
  const { data, call, sealed: { store, desk, hall }, tell, t } = useLink()
  const [finder, setFinder] = useState<Finder | null>(null)
  const [steps, setSteps] = useState(0)
  const said = (error: unknown) => tell('say', reasonOf(error, t))
  useEffect(() => {
    if (store && desk && hall) Finder.open({ store, desk, hall, ask: call, room: data.room }).then(setFinder, said)
  }, [])
  const goesBack = async () => {
    await finder?.goesBack().catch(said)
    setSteps((before) => before + 1)
  }
  return { finder, steps, goesBack }
}

export function Sought({ query, onQuery, onClose }: { query: string; onQuery: (query: string) => void; onClose: () => void }) {
  const { data, t, tell, locale } = useLink()
  const { finder, steps, goesBack } = useFinder()
  const [found, setFound] = useState<Found[]>([])
  const [isBusy, setBusy] = useState(false)
  const field = useRef<HTMLInputElement>(null)
  const changes = data.messages.flatMap((one) => one.change?.id ?? []).join()
  useEffect(() => field.current?.focus(), [])
  useEffect(() => {
    if (finder === null) return
    let isGone = false
    const timer = setTimeout(() => void finder.finds(query).then((all) => (isGone ? undefined : setFound(all)), () => undefined), WAIT_MS)
    return () => {
      isGone = true
      clearTimeout(timer)
    }
  }, [finder, query, steps, changes])
  const reach = finder?.reach
  const nameOf = ({ person }: Found): string => data.sealed?.people.find(({ id }) => id.startsWith(`@${person}:`))?.name ?? ''
  const further = () => {
    setBusy(true)
    void goesBack().finally(() => setBusy(false))
  }
  return (
    <section className="sought" aria-label={t('sealed.find.label')} onKeyDown={(event) => (event.key === 'Escape' ? onClose() : undefined)}>
      <div className="find"><Icon name="search" /><input ref={field} value={query} placeholder={t('sealed.find.label')} aria-label={t('sealed.find.label')} onChange={(event) => onQuery(event.target.value)} /><Tool icon="close" label={t('sealed.find.close')} onPress={onClose} /></div>
      <ul>
        {found.map((one, at) => (
          <li key={one.id}>{one.mark === null || one.mark === found[at - 1]?.mark ? null : <p className="quiet">{t(`sealed.mark.${one.mark}`).replace('{name}', nameOf(one))}</p>}<button type="button" onClick={() => tell('go', pathOf(data.room, { at: one.id }))}><span><b>{nameOf(one)}</b> <span className="quiet">{whenOf(one.at, locale)}</span></span><span className="words">{one.text}</span></button></li>
        ))}
      </ul>
      <p className="quiet" role="status">
        {finder === null ? t('sealed.find.reads') : found.length === 0 && query.trim() !== '' ? `${t('sealed.find.none')} ` : ''}
        {reach ? (reach.complete ? t('sealed.find.whole') : <>{t('sealed.find.back').replace('{day}', dayOf(new Date(reach.at).toISOString(), locale))} <button type="button" className="link" disabled={isBusy} onClick={further}>{t('sealed.find.further')}</button></>) : null}
      </p>
    </section>
  )
}
