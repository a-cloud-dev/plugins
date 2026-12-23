import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { pathOf } from '../page/shared/rooms.ts'
import { de } from '../page/texts/de.ts'
import { en } from '../page/texts/en.ts'
import { LinkContext } from './talk/context.ts'
import { callsOf, type Link, type TalkData } from './talk/link.ts'
import { Room } from './talk/Room.tsx'
import './talk/talk.css'

type Fixed = Pick<Link, 'call' | 'tell' | 'wish' | 'upload' | 'read' | 'addressOf'>

function Talk({ surface, fixed }: { surface: SurfaceArea<TalkData>; fixed: Fixed }) {
  const [data, setData] = useState(surface.data)
  const [files, setFiles] = useState(surface.files)
  const [locale, setLocale] = useState(surface.theme.locale)
  useEffect(() => {
    surface.onData(setData)
    surface.onFiles(setFiles)
    surface.onTheme((theme) => setLocale(theme.locale))
    surface.send('ready')
  }, [])
  const texts: Record<string, string> = locale.startsWith('de') ? de : en
  const link: Link = { ...fixed, data, files, locale: texts.locale ?? 'en', t: (key) => texts[key] ?? key }
  return (
    <LinkContext value={link}>
      <Room key={`${data.room} ${data.at ?? ''}`} />
    </LinkContext>
  )
}

export default function draw(surface: SurfaceArea<TalkData>): void {
  const fixed: Fixed = {
    call: callsOf(surface),
    tell: (type, data = null) => surface.send(type, data),
    wish: (wish, message) => surface.send('wish', { wish, message: message.id }),
    upload: surface.upload,
    read: surface.read,
    addressOf: ({ room, id, thread }) => `${new URL(surface.assets, location.href).origin}/apps/chat${pathOf(room, { at: thread ?? id, thread })}`,
  }
  const root = document.createElement('div')
  root.id = 'talk'
  document.body.append(root)
  createRoot(root).render(<Talk surface={surface} fixed={fixed} />)
}
