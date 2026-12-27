import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { OpenFile } from './core/file.ts'
import { LocaleContext } from './core/words.ts'
import './pdf.css'
import './panels.css'
import '@a-cloud/ui/surface.css'
import { Editor } from './pdf/Editor.tsx'
import { useOpened } from './pdf/opened.ts'
import { Opening } from './ui/Opening.tsx'
import { Safe } from './ui/Safe.tsx'

type Area = SurfaceArea<OpenFile>

function Shown({ surface }: { surface: Area }) {
  const { opened, step, reason, open } = useOpened(surface)
  if (opened) return <Editor surface={surface} {...opened} />
  return <Opening file={surface.data} step={step} reason={reason} onHome={() => surface.send('home')} onAgain={() => surface.send('again')} onPassword={open} />
}

function Root({ surface }: { surface: Area }) {
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  return (
    <LocaleContext value={theme.locale}>
      <Safe onAgain={() => surface.send('again')}>
        <Shown surface={surface} />
      </Safe>
    </LocaleContext>
  )
}

export default function draw(surface: Area): void {
  const root = document.createElement('div')
  root.id = 'pdf'
  document.body.append(root)
  createRoot(root).render(<Root surface={surface} />)
}
