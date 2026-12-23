import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { OpenFile } from './core/file.ts'
import { LocaleContext } from './core/words.ts'
import './editor.css'
import './sheet.css'
import { SHEET } from './sheet/app.tsx'
import { Shell } from './suite/Shell.tsx'
import { Opening } from './ui/Opening.tsx'
import { WORD } from './word/app.tsx'

type Area = SurfaceArea<OpenFile>

function Editor({ surface }: { surface: Area }) {
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  const file = surface.data
  const shared = { surface, dark: theme.dark }
  return (
    <LocaleContext value={theme.locale}>
      {file.kind === 'document' ? <Shell app={WORD} file={file} {...shared} /> : file.kind === 'sheet' ? <Shell app={SHEET} file={file} {...shared} /> : <Opening file={file} step="failed" reason={null} onHome={() => surface.send('home')} />}
    </LocaleContext>
  )
}

export default function draw(surface: Area): void {
  const root = document.createElement('div')
  root.id = 'office'
  document.body.append(root)
  createRoot(root).render(<Editor surface={surface} />)
}
