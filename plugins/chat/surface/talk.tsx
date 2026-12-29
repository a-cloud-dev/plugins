import '@a-cloud/ui/surface.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useCallback, useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { talk as de } from '../page/texts/de.talk.ts'
import { talk as en } from '../page/texts/en.talk.ts'
import { useSealed } from './sealed/useSealed.ts'
import { inTurn } from '../page/shared/queue.ts'
import { seenOf } from '../page/shared/rooms.ts'
import { ActivityList } from './talk/ActivityList.tsx'
import { Beginning } from './talk/Beginning.tsx'
import { LinkContext } from './talk/context.ts'
import { useKeys } from './talk/keys.ts'
import { readyToType } from './talk/ready.ts'
import { callsOf, NOTHING, type DeskData, type Link } from './talk/link.ts'
import { CallsList, History } from './talk/CallsArea.tsx'
import { useHere } from './talk/useHere.ts'
import { useReturn } from './talk/useReturn.ts'
import { useTone } from './talk/useTone.ts'
import { RailList } from './talk/Rail.tsx'
import { Room } from './talk/Room.tsx'
import './talk/talk.css'
import './talk/rail.css'
import './talk/calls.css'

const UPLOADS = 2
const READS = 4

type Fixed = Pick<Link, 'call' | 'tell' | 'wish' | 'upload' | 'read' | 'addressOf' | 'open' | 'download' | 'menu' | 'emoji' | 'onHold' | 'around'>

function Desk({ surface, fixed }: { surface: SurfaceArea<DeskData>; fixed: Fixed }) {
  const [{ rail, open, resting, notices, calls, ringing, leaving, barred, signs, part, current, begins, sealing, asks, away }, setData] = useState(surface.data)
  const [files, setFiles] = useState(surface.files)
  const [locale, setLocale] = useState(surface.theme.locale)
  useEffect(() => {
    surface.onData(setData)
    surface.onFiles(setFiles)
    surface.onTheme((theme) => setLocale(theme.locale))
    surface.onFocus(readyToType)
    surface.send('ready')
  }, [])
  const texts: Record<string, string> = locale.startsWith('de') ? de : en
  const t = useCallback((key: string) => texts[key] ?? key, [texts])
  const seen = seenOf(open, part === 'all' && resting, innerWidth)
  const { data: read, call, upload, sealed } = useSealed({ surface, call: fixed.call, upload: fixed.upload, me: sealing, doesAsk: asks, away, data: seen, isRoom: part !== 'list', t, tell: fixed.tell })
  const link: Link = { ...fixed, call, upload, sealed, data: read ?? (begins ? { ...NOTHING, people: begins.names, canBegin: true } : NOTHING), rail, ringing, leaving, barred, signs, part, current, begins, files, locale: texts.locale ?? 'en', t }
  useReturn()
  useHere(rail, fixed.call)
  useTone(part !== 'room' && ringing !== null && rail.own.presence !== 'dnd')
  if (begins) return <LinkContext value={link}><Beginning /></LinkContext>
  const list = calls ? <CallsList calls={calls} /> : notices ? <ActivityList notices={notices} /> : <RailList />
  const choose = notices ? (notices.length > 0 ? t('activity.choose') : null) : rail.area === 'teams' ? t('teams.choose') : t('chat.choose')
  const main = calls ? <History calls={calls} /> : seen ? <Room key={`${seen.room} ${seen.at ?? ''}`} /> : <div className="choose">{choose}</div>
  return (
    <LinkContext value={link}>
      {part === 'list' || !seen ? <ListKeys /> : null}
      <main className={`desk only-${part}${seen ? ' opened' : ''}${calls ? ' calling' : ''}`}>
        {part === 'room' ? null : list}
        {part === 'list' ? null : main}
      </main>
    </LinkContext>
  )
}

function ListKeys() {
  useKeys(null)
  return null
}

export default function draw(surface: SurfaceArea<DeskData>): void {
  const fixed: Fixed = {
    call: callsOf(surface),
    around: surface,
    tell: (type, data = null) => surface.send(type, data),
    wish: (wish, messages) => surface.send('wish', { wish, messages: messages.map((message) => message.id) }),
    upload: inTurn(UPLOADS, surface.upload),
    read: inTurn(READS, surface.read),
    open: surface.open,
    download: surface.download,
    menu: surface.menu,
    emoji: surface.emoji,
    onHold: surface.onHold,
    addressOf: (path) => `${new URL(surface.assets, location.href).origin}/apps/chat${path}`,
  }
  const root = document.createElement('div')
  root.id = 'talk'
  document.body.append(root)
  createRoot(root).render(<Desk surface={surface} fixed={fixed} />)
}
