import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { de } from '../page/texts/de.ts'
import { en } from '../page/texts/en.ts'
import { ActivityList } from './talk/ActivityList.tsx'
import { LinkContext } from './talk/context.ts'
import { callsOf, NOTHING, type DeskData, type Link } from './talk/link.ts'
import { CallsArea } from './talk/CallsArea.tsx'
import { Ring } from './talk/Ring.tsx'
import { RailList } from './talk/Rail.tsx'
import { Room } from './talk/Room.tsx'
import './talk/talk.css'
import './talk/rail.css'
import './talk/calls.css'

const EDGE = 16
const PATIENCE = 600

type Fixed = Pick<Link, 'call' | 'tell' | 'wish' | 'upload' | 'read' | 'addressOf'>

function useHeight(surface: SurfaceArea<DeskData>): boolean {
  const [isFitted, setFitted] = useState(false)
  useEffect(() => {
    let told = 0
    let width = innerWidth
    const eye = new IntersectionObserver(([seen]) => {
      const room = Math.floor(seen?.intersectionRect.height ?? 0) - EDGE
      if (room < 240 || innerHeight - room <= EDGE) return setFitted(true)
      if (Math.abs(room - told) < 2) return
      told = room
      surface.send('height', room)
    }, { threshold: Array.from({ length: 101 }, (_, at) => at / 100) })
    eye.observe(document.documentElement)
    const late = setTimeout(() => setFitted(true), PATIENCE)
    const again = () => {
      if (innerWidth === width) return
      width = innerWidth
      told = 0
      surface.send('height', null)
    }
    addEventListener('resize', again)
    return () => {
      eye.disconnect()
      clearTimeout(late)
      removeEventListener('resize', again)
    }
  }, [])
  return isFitted
}

function Desk({ surface, fixed }: { surface: SurfaceArea<DeskData>; fixed: Fixed }) {
  const [{ rail, open, resting, notices, calls, ringing, leaving }, setData] = useState(surface.data)
  const [files, setFiles] = useState(surface.files)
  const [locale, setLocale] = useState(surface.theme.locale)
  const isFitted = useHeight(surface)
  useEffect(() => {
    surface.onData(setData)
    surface.onFiles(setFiles)
    surface.onTheme((theme) => setLocale(theme.locale))
    surface.send('ready')
  }, [])
  const texts: Record<string, string> = locale.startsWith('de') ? de : en
  const t = (key: string) => texts[key] ?? key
  const link: Link = { ...fixed, data: open ?? NOTHING, rail, ringing, leaving, files, locale: texts.locale ?? 'en', t }
  const isShown = open !== null && !(resting && innerWidth <= 760)
  if (!isFitted) return null
  return (
    <LinkContext value={link}>
      <div className={`desk${isShown ? ' opened' : ''}${calls ? ' calling' : ''}`}>
        {calls ? <CallsArea calls={calls} /> : notices ? <ActivityList notices={notices} /> : <RailList />}
        {calls ? null : isShown ? <Room key={`${open.room} ${open.at ?? ''}`} /> : <main className="choose">{t(notices ? 'activity.choose' : rail.area === 'chat' ? 'chat.choose' : 'teams.choose')}</main>}
        <Ring />
      </div>
    </LinkContext>
  )
}

export default function draw(surface: SurfaceArea<DeskData>): void {
  const fixed: Fixed = {
    call: callsOf(surface),
    tell: (type, data = null) => surface.send(type, data),
    wish: (wish, message) => surface.send('wish', { wish, message: message.id }),
    upload: surface.upload,
    read: surface.read,
    addressOf: (path) => `${new URL(surface.assets, location.href).origin}/apps/chat${path}`,
  }
  const root = document.createElement('div')
  root.id = 'talk'
  document.body.append(root)
  createRoot(root).render(<Desk surface={surface} fixed={fixed} />)
}
