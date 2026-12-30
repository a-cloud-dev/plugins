import type { SurfaceArea } from '@a-cloud/ui/surface'
import '@a-cloud/ui/surface.css'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { isRecord, text } from './core/fields.ts'
import { given } from './core/given.ts'
import { pause } from './core/past.ts'
import { renew } from './core/renewing.ts'
import { LocaleContext, said } from './core/words.ts'
import { Workspace } from './core/workspace.ts'
import './desk.css'
import './code.css'
import './past.css'
import './remarks.css'
import './rich.css'
import { Runner } from './tex/running.ts'
import { App } from './ui/App.tsx'
import { AroundContext, type Around } from './ui/around.ts'
import { convertFirst } from './ui/converting.ts'
import { unpackFirst } from './ui/unpacking.ts'
import { citeNew, NEW_SOURCE } from './ui/describing.ts'
import { bringSource, fetchSource, sourcesElsewhere } from './ui/sourcing.ts'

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
  work.sourcing = { fetch: (file, doi, at) => void fetchSource(around, file, doi, at), elsewhere: (typed) => sourcesElsewhere(around, typed), bring: (source) => bringSource(around, source), create: (file, at) => void citeNew(around, file, at), label: () => said(NEW_SOURCE, surface.theme.locale) }
  surface.onFocus(work.focus)
  surface.onMessage(({ type, data }) => {
    if (type === 'undo') undo?.()
    if (type === 'still') void pause(Number(data) - 1).then(() => work.room.still()).finally(() => surface.send('still'))
    if (type === 'saved') work.room.saved(text(data))
    if (type === 'fresh') void renew(work, data).then((isDone) => isDone || tell(said(['The new text could not be put in. Take the file once more.', 'Der neue Text ließ sich nicht einsetzen. Hol die Datei noch einmal.'], surface.theme.locale)))
    if (type === 'text' && isRecord(data)) work.bring(text(data.id), text(data.body))
  })
  const root = document.createElement('div')
  root.id = 'latex'
  document.body.append(root)
  createRoot(root).render(<Root around={around} />)
  const first = given(surface.data).unpack
  void work.start().then(() => (first ? unpackFirst(around, first) : convertFirst(around))).catch(() => surface.send('again'))
}
