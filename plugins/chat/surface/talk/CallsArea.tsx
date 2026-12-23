import { useEffect, useState } from 'react'
import type { CallLine, PersonLine } from '../../page/generated.ts'
import { oftenOf, runsOf, WAYS, type Run } from '../../page/shared/calls.ts'
import { spanOf, whenOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { useLink, useStartCall } from './context.ts'
import { Face, RoomFace } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { newKey } from './link.ts'
import { Own } from './ListHead.tsx'

const WAIT_MS = 200
const MOST_FOUND = 6

type Person = Pick<PersonLine, 'id' | 'name'>

function useFound(typed: string): Person[] {
  const { call } = useLink()
  const [found, setFound] = useState<Person[]>([])
  const text = typed.trim()
  useEffect(() => {
    if (text === '') return setFound([])
    let isOver = false
    const timer = setTimeout(() => {
      void call('/find-people', { text }).then(({ value }) => {
        if (!isOver) setFound(((value ?? []) as unknown as Person[]).slice(0, MOST_FOUND))
      })
    }, WAIT_MS)
    return () => {
      isOver = true
      clearTimeout(timer)
    }
  }, [text])
  return found
}

function useDial() {
  const { call, tell } = useLink()
  const start = useStartCall()
  return async (people: Person[], audio: boolean) => {
    const { ok, value, reason } = await call('/talk', { people: people.map((person) => person.id), key: newKey() })
    const room = value?.go?.split('/')[2]?.split('?')[0]
    if (!ok || !room) tell('say', reason)
    else await start(decodeURIComponent(room), audio)
  }
}

function Ways({ name, onCall }: { name: string; onCall: (audio: boolean) => void }) {
  const { t } = useLink()
  return (
    <>
      <Tool icon="video" label={`${t('call.video')}: ${name}`} onPress={() => onCall(false)} />
      <Tool icon="phone" label={`${t('call.audio')}: ${name}`} onPress={() => onCall(true)} />
    </>
  )
}

function Dialling() {
  const { t } = useLink()
  const dial = useDial()
  const [typed, setTyped] = useState('')
  const [chosen, setChosen] = useState<Person[]>([])
  const found = useFound(typed).filter((person) => !chosen.some((one) => one.id === person.id))
  const add = (person: Person | undefined) => {
    if (!person) return
    setChosen([...chosen, { id: person.id, name: person.name }])
    setTyped('')
  }
  return (
    <>
      <div className="find">
        <Icon name="search" />
        <input value={typed} placeholder={t('calls.whom')} aria-label={t('calls.whom')} onChange={(event) => setTyped(event.target.value)} onKeyDown={(event) => (event.key === 'Enter' ? add(found[0]) : undefined)} />
      </div>
      {chosen.length === 0 ? null : (
        <div className="filters dialled">
          {chosen.map((person) => <button key={person.id} type="button" className="chip" aria-label={`${t('calls.drop')}: ${person.name}`} onClick={() => setChosen(chosen.filter((one) => one.id !== person.id))}>{person.name} <Icon name="close" /></button>)}
          <Ways name={chosen.map((person) => person.name).join(', ')} onCall={(audio) => void dial(chosen, audio)} />
        </div>
      )}
      {found.length === 0 ? null : (
        <ul className="people" aria-label={t('people.found')}>
          {found.map((person) => (
            <li key={person.id}>
              <button type="button" className="conv" onClick={() => add(person)}><Face name={person.name} /><span className="named">{person.name}</span></button>
              <Ways name={person.name} onCall={(audio) => void dial([person], audio)} />
            </li>
          ))}
        </ul>
      )}
    </>
  )
}

function Often({ calls }: { calls: CallLine[] }) {
  const { t, tell } = useLink()
  const start = useStartCall()
  const often = oftenOf(calls)
  if (often.length === 0) return null
  return (
    <section>
      <h2><span className="name">{t('calls.often')}</span></h2>
      <ul className="people">
        {often.map((call) => {
          const name = call.title || t('room.nameless')
          return (
            <li key={call.room}>
              <button type="button" className="conv" title={t('meeting.chat')} onClick={() => tell('go', pathOf(call.room))}><RoomFace name={name} kind={call.direct ? 'direct' : 'group'} /><span className="named">{name}</span></button>
              <Ways name={name} onCall={(audio) => void start(call.room, audio)} />
            </li>
          )
        })}
      </ul>
    </section>
  )
}

function Past({ call, times }: Run) {
  const { t, locale } = useLink()
  const start = useStartCall()
  const isMissed = call.way === 'missed'
  const name = call.title || t('room.nameless')
  const about = [t(`calls.way.${call.way}`), times === 1 && call.seconds > 0 && !isMissed ? spanOf(call.seconds) : ''].filter(Boolean).join(' · ')
  return (
    <li className={isMissed ? 'missed' : undefined}>
      <RoomFace name={name} kind={call.direct ? 'direct' : 'group'} />
      <div className="past-who">
        <span className="named">{times > 1 ? `${name} (${times})` : name}</span>
        <span className="last"><Icon name={call.video ? 'video' : 'phone'} /> {call.live ? t('call.running') : about}</span>
      </div>
      <time dateTime={call.started_at}>{whenOf(call.started_at, locale)}</time>
      {call.live ? <button type="button" className="button strong" onClick={() => void start(call.room, !call.video)}>{t('call.join')}</button> : <Tool icon={call.video ? 'video' : 'phone'} label={`${t('calls.back')}: ${name}`} onPress={() => void start(call.room, !call.video)} />}
    </li>
  )
}

function History({ calls }: { calls: CallLine[] }) {
  const { t } = useLink()
  const [way, setWay] = useState<string>('all')
  const shown = calls.filter((call) => way === 'all' || call.way === way)
  if (calls.length === 0) return <div className="choose"><b>{t('calls.empty')}</b><br />{t('calls.about')}</div>
  return (
    <div className="history">
      <header className="head-bar">
        <h2>{t('calls.history')}</h2>
        <div className="ways" role="group" aria-label={t('list.filter')}>
          {['all', ...WAYS].map((one) => <button key={one} type="button" aria-pressed={way === one} onClick={() => setWay(one)}>{t(`calls.only.${one}`)}</button>)}
        </div>
      </header>
      <ul>{runsOf(shown).map((run) => <Past key={run.call.id} {...run} />)}</ul>
      {shown.length === 0 ? <p className="none">{t('calls.nothing')}</p> : null}
    </div>
  )
}

export function CallsArea({ calls }: { calls: CallLine[] }) {
  const { t } = useLink()
  return (
    <>
      <nav className="rail" aria-label={t('nav.calls')}>
        <header className="list-head"><Own /><h1>{t('nav.calls')}</h1></header>
        <div className="groups dial"><Dialling /><Often calls={calls} /></div>
      </nav>
      <History calls={calls} />
    </>
  )
}
