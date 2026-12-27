import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { OpenFile } from './core/file.ts'
import { menuByKey } from './core/menukey.ts'
import { LocaleContext } from './core/words.ts'
import './editor.css'
import './backstage.css'
import './options.css'
import './sheet.css'
import { SHEET } from './sheet/app.tsx'
import { AskContext } from './ui/asked.ts'
import './slides.css'
import './crop.css'
import './together.css'
import { SLIDES } from './slides/app.tsx'
import { Shell } from './suite/Shell.tsx'
import { WORD } from './word/app.tsx'

type Area = SurfaceArea<OpenFile>

function Editor({ surface }: { surface: Area }) {
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  const [file, setFile] = useState(surface.data)
  useEffect(() => surface.onData((data) => setFile((held) => ({ ...held, name: data.name }))), [surface])
  const shared = { surface, dark: theme.dark }
  return (
    <AskContext value={surface.menu}>
      <LocaleContext value={theme.locale}>
        {file.kind === 'document' ? <Shell app={WORD} file={file} {...shared} /> : file.kind === 'sheet' ? <Shell app={SHEET} file={file} {...shared} /> : <Shell app={SLIDES} file={file} {...shared} />}
      </LocaleContext>
    </AskContext>
  )
}

export default function draw(surface: Area): void {
  const root = document.createElement('div')
  root.id = 'office'
  document.addEventListener('keydown', menuByKey)
  document.body.append(root)
  createRoot(root).render(<Editor surface={surface} />)
}
