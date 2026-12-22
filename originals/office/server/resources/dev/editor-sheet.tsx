import '../css/app.css'
import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { setLocale } from '@/i18n'
import type { Locale } from '@/i18n'
import { Button } from '@/ui/shadcn/button'
import { Input } from '@/ui/shadcn/input'
import { labelsFor } from '@/features/office/engine/labels'
import { presentationAdapter } from '@/features/office/engine/adapters/presentation'
import { spreadsheetAdapter } from '@/features/office/engine/adapters/spreadsheet'
import { EditorHost } from '@/ui/editor/EditorHost'
import { EngineSession } from '@/ui/editor/engine/session'

declare global {
  interface Window {
    savedWorkbook?: number[]
  }
}

const deck = (name: string): boolean => name.endsWith('.pptx')

function Harness({ locale }: { locale: Locale }) {
  const [palette, setPalette] = useState(false)
  const [session, setSession] = useState<EngineSession | null>(null)
  const [name, setName] = useState('')
  const open = async (file: File | undefined) => {
    if (!file) return
    setName(file.name)
    setSession(await EngineSession.open(deck(file.name) ? 'presentation' : 'spreadsheet', file.name, new Uint8Array(await file.arrayBuffer())))
  }
  if (!session) return <Input type="file" aria-label="Open workbook" data-testid="open-file" onChange={(event) => void open(event.target.files?.[0])} />
  const save = () => {
    void session.save(deck(name) ? "pptx" : "xlsx").then((bytes) => { window.savedWorkbook = [...bytes] })
  }
  return (
    <div className="h-dvh">
      <EditorHost
        session={session}
        adapter={deck(name) ? presentationAdapter : spreadsheetAdapter}
        readOnly={false}
        collab={false}
        label={name}
        labels={labelsFor(locale)}
        paletteOpen={palette}
        onPaletteOpenChange={setPalette}
        actions={<Button data-testid="save-workbook" onClick={save}>Save</Button>}
      />
    </div>
  )
}

const params = new URLSearchParams(window.location.search)
document.documentElement.dataset.theme = params.get('theme') === 'dark' ? 'dark' : 'light'
const locale = params.get('lang') === 'de' ? 'de' : 'en'
setLocale(locale)
const root = document.getElementById('app')
if (root) createRoot(root).render(<Harness locale={locale} />)
