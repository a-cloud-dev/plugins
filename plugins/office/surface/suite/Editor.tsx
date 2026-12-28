import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { Session } from '../core/session.ts'
import { menuByKey } from '../core/menukey.ts'
import { LocaleContext } from '../core/words.ts'
import { AskContext } from '../ui/asked.ts'
import type { App, Area } from './app.ts'
import { Shell } from './Shell.tsx'
import '@a-cloud/ui/surface.css'
import '../editor.css'
import '../backstage.css'
import '../options.css'
import '../sheet.css'
import '../slides.css'
import '../crop.css'
import '../together.css'

function Editor<S extends Session>({ app, surface }: { app: App<S>; surface: Area }) {
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  const [file, setFile] = useState(surface.data)
  useEffect(() => surface.onData((data) => setFile((held) => ({ ...held, name: data.name }))), [surface])
  return (
    <AskContext value={surface.menu}>
      <LocaleContext value={theme.locale}>
        <Shell app={app} file={file} surface={surface} dark={theme.dark} />
      </LocaleContext>
    </AskContext>
  )
}

export const editing =
  <S extends Session>(app: App<S>) =>
  (surface: Area): void => {
    const root = document.createElement('div')
    root.id = 'office'
    document.addEventListener('keydown', menuByKey)
    document.body.append(root)
    createRoot(root).render(<Editor app={app} surface={surface} />)
  }
