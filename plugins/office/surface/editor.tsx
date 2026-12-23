import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import type { OpenFile } from './core/file.ts'
import { LocaleContext } from './core/words.ts'
import './editor.css'
import { Opening } from './ui/Opening.tsx'
import { WordEditor } from './word/WordEditor.tsx'

type Area = SurfaceArea<OpenFile>

const EDITORS = { document: WordEditor, sheet: null, slides: null }

function Editor({ surface }: { surface: Area }) {
  const [theme, setTheme] = useState(surface.theme)
  useEffect(() => surface.onTheme(setTheme), [surface])
  const file = surface.data
  const Shown = EDITORS[file.kind]
  return <LocaleContext value={theme.locale}>{Shown ? <Shown surface={surface} file={file} dark={theme.dark} /> : <Opening file={file} step="failed" reason={null} onHome={() => surface.send('home')} />}</LocaleContext>
}

export default function draw(surface: Area): void {
  const root = document.createElement('div')
  root.id = 'office'
  document.body.append(root)
  createRoot(root).render(<Editor surface={surface} />)
}
