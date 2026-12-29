import type { SurfaceArea } from '@a-cloud/ui/surface'
import '@a-cloud/ui/surface.css'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { isRecord, text } from './core/fields.ts'
import { LocaleContext } from './core/words.ts'
import { Workspace } from './core/workspace.ts'
import './desk.css'
import './code.css'
import './past.css'
import './remarks.css'
import './rich.css'
import { Runner } from './tex/running.ts'
import { App } from './ui/App.tsx'
import { AroundContext, type Around } from './ui/around.ts'

function Root({ around }: { around: Around }) {
  const { surface } = around.work
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  return (
    <LocaleContext value={theme.locale}>
      <AroundContext value={around}>
        <App />
      </AroundContext>
    </LocaleContext>
  )
}

export default function draw(surface: SurfaceArea): void {
  const work = new Workspace(surface)
  const runner = new Runner(work)
  let undo: (() => void) | undefined
  const tell: Around['tell'] = (words, back) => {
    undo = back
    surface.send('news', { words, undo: back !== undefined })
  }
  const around: Around = { work, runner, tell }
  surface.onFocus(work.focus)
  surface.onMessage(({ type, data }) => {
    if (type === 'undo') undo?.()
    if (type === 'text' && isRecord(data)) work.bring(text(data.id), text(data.body))
  })
  const root = document.createElement('div')
  root.id = 'latex'
  document.body.append(root)
  createRoot(root).render(<Root around={around} />)
  void work.start().catch(() => surface.send('again'))
}
