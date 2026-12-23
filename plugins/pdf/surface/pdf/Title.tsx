import { ArrowLeft, Check, CloudAlert, CloudUpload, Download, LoaderCircle, Lock, Printer, Redo2, Search, Undo2, type LucideIcon } from 'lucide-react'
import { useRef } from 'react'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import type { SaveState } from '../core/saving.ts'
import { IconButton } from '../ui/Button.tsx'
import { Logo } from '../ui/Logo.tsx'
import { openPanel, takeTool, useFrame, useHost, useSession, type Panel } from './host.ts'

const STATES: Record<SaveState, { words: Words; icon: LucideIcon }> = {
  saved: { words: ['Saved', 'Gespeichert'], icon: Check },
  changed: { words: ['Saving…', 'Wird gespeichert …'], icon: CloudUpload },
  saving: { words: ['Saving…', 'Wird gespeichert …'], icon: CloudUpload },
  conflict: { words: ['Changed by someone else', 'Von jemand anderem geändert'], icon: CloudAlert },
  failed: { words: ['Not saved, trying again', 'Nicht gespeichert, neuer Versuch folgt'], icon: CloudAlert },
  locked: { words: ['Read only', 'Nur lesen'], icon: Lock },
}

const OPEN = { words: ['Not saved yet', 'Noch nicht gespeichert'] as Words, icon: CloudUpload }

function Saved() {
  const say = useWords()
  const { saving, session } = useHost()
  const { state } = useStore(saving.store, (held) => held)
  const open = useStore(session.drafts.store, (held) => held.open)
  const { words, icon: Icon } = open && state === 'saved' ? OPEN : STATES[state]
  return (
    <span className={`state ${state}`} role="status" title={say(words)}>
      <Icon size={14} aria-hidden />
      <span>{say(words)}</span>
    </span>
  )
}

function Undoing() {
  const { session } = useHost()
  const state = useSession(({ view }) => view.state)
  const loading = useSession(({ editing }) => editing === 'loading')
  const say = useWords()
  return (
    <>
      <IconButton icon={Undo2} words={['Undo', 'Rückgängig']} keys="Mod+Z" off={!state?.undo} onPress={() => void session.undo()} />
      <IconButton icon={Redo2} words={['Redo', 'Wiederholen']} keys="Mod+Shift+Z" off={!state?.redo} onPress={() => void session.redo()} />
      {loading ? <LoaderCircle className="turning" size={16} role="status" aria-label={say(['Getting the tools ready', 'Die Werkzeuge werden vorbereitet'])} /> : null}
    </>
  )
}

const MODES: readonly { panel: Panel; words: Words }[] = [
  { panel: 'all', words: ['All tools', 'Alle Werkzeuge'] },
  { panel: 'edit', words: ['Edit', 'Bearbeiten'] },
  { panel: 'export', words: ['Convert', 'Umwandeln'] },
  { panel: 'sign', words: ['Sign', 'Unterschreiben'] },
]

export function Modes() {
  const host = useHost()
  const say = useWords()
  const panel = useFrame((frame) => frame.panel)
  return (
    <nav className="modes" aria-label={say(['Tools', 'Werkzeuge'])}>
      {MODES.map((mode) => (
        <button key={mode.panel} type="button" aria-pressed={panel === mode.panel} onClick={() => openPanel(host, panel === mode.panel ? null : mode.panel)}>
          {say(mode.words)}
        </button>
      ))}
    </nav>
  )
}

export function Title() {
  const host = useHost()
  const say = useWords()
  const { file, saving, surface, frame, print } = host
  const mayPrint = useSession(({ view }) => view.state?.allows.print ?? true)
  const search = useFrame((held) => held.search)
  const warned = useRef(false)
  const home = async () => {
    if ((await saving.now()) || warned.current) return surface.send('home')
    warned.current = true
    frame.set({ told: say(['Your last changes are not saved. Click once more to leave without them.', 'Deine letzten Änderungen sind nicht gespeichert. Klicke noch einmal, um ohne sie zu gehen.']) })
  }
  const download = async () => {
    if (!(await saving.now())) return frame.set({ told: say(['Your last changes are not saved, so the download would be without them. Keep them as a copy first.', 'Deine letzten Änderungen sind nicht gespeichert und würden im Download fehlen. Sichere sie zuerst als Kopie.']) })
    await surface.download('content').catch(() => frame.set({ told: say(['The file could not be downloaded. Click once more.', 'Die Datei ließ sich nicht herunterladen. Klicke noch einmal.']) }))
  }
  const seek = () => {
    takeTool(host, 'select')
    frame.set({ search: { ...search, open: !search.open } })
  }
  return (
    <header className="title">
      <IconButton icon={ArrowLeft} words={['All PDFs', 'Alle PDFs']} onPress={() => void home()} />
      <Logo />
      <h1>
        <button type="button" title={`${file.name}, ${say(['properties', 'Eigenschaften'])}`} onClick={() => frame.set({ dialog: 'about' })}>
          {file.name}
        </button>
      </h1>
      <Saved />
      <i className="gap" />
      <Undoing />
      <span className="bar" aria-hidden />
      <IconButton icon={Search} words={['Search', 'Suchen']} keys="Mod+F" pressed={search.open} onPress={seek} />
      <IconButton icon={Printer} words={['Print', 'Drucken']} keys="Mod+P" off={!mayPrint} onPress={print} />
      <IconButton icon={Download} words={['Download', 'Herunterladen']} onPress={() => void download()} />
      <span className="sr">{say(['Editor for PDF files', 'Editor für PDF-Dateien'])}</span>
    </header>
  )
}
