import { ArrowLeft, Copy, FileOutput, FolderOpen, Info, Plus, Printer, Settings, type LucideIcon } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'

export type Format = { extension: string; words: Words }
export type Place = 'info' | 'export' | 'options'

type Props = {
  name: string
  back: Words
  formats: readonly Format[]
  onClose: () => void
  onHome: () => void
  onCopy: () => void
  onPrint: () => void
  onExport: (extension: string) => Promise<void>
  options?: ReactNode
  children: ReactNode
}

function Export({ formats, onExport }: Pick<Props, 'formats' | 'onExport'>) {
  const say = useWords()
  const [busy, setBusy] = useState<string | null>(null)
  return (
    <section>
      <h2>{say(['Export', 'Exportieren'])}</h2>
      <p className="soft">{say(['The new file goes into the folder of your new files.', 'Die neue Datei kommt in den Ordner deiner neuen Dateien.'])}</p>
      <ul className="formats">
        {formats.map(({ extension, words }) => (
          <li key={extension}>
            <button
              type="button"
              disabled={busy !== null}
              onClick={() => {
                setBusy(extension)
                void onExport(extension).finally(() => setBusy(null))
              }}
            >
              <b>{extension.toUpperCase()}</b>
              <span>{busy === extension ? say(['Being written…', 'Wird geschrieben …']) : say(words)}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}

export function Backstage({ name, back, formats, onClose, onHome, onCopy, onPrint, onExport, options, children }: Props) {
  const say = useWords()
  const [place, setPlace] = useState<Place>('info')
  const first = useRef<HTMLButtonElement>(null)
  const close = useRef(onClose)
  close.current = onClose
  useEffect(() => {
    first.current?.focus()
    const leave = (event: KeyboardEvent) => event.key === 'Escape' && document.activeElement === document.body && close.current()
    window.addEventListener('keydown', leave)
    return () => window.removeEventListener('keydown', leave)
  }, [])
  const item = (words: Words, icon: LucideIcon, onClick: () => void, on?: boolean) => {
    const Icon = icon
    return (
      <button type="button" aria-current={on ? 'page' : undefined} onClick={onClick}>
        <Icon size={18} strokeWidth={1.75} aria-hidden />
        {say(words)}
      </button>
    )
  }
  return (
    <div className="backstage" role="dialog" aria-modal aria-label={say(['File', 'Datei'])} onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      <nav>
        <button ref={first} type="button" aria-label={say(back)} onClick={onClose}>
          <ArrowLeft size={20} aria-hidden />
        </button>
        {item(['New', 'Neu'], Plus, onHome)}
        {item(['Open', 'Öffnen'], FolderOpen, onHome)}
        {item(['Info', 'Informationen'], Info, () => setPlace('info'), place === 'info')}
        {item(['Save a copy', 'Kopie speichern'], Copy, onCopy)}
        {item(['Print', 'Drucken'], Printer, onPrint)}
        {item(['Export', 'Exportieren'], FileOutput, () => setPlace('export'), place === 'export')}
        {options ? item(['Options', 'Optionen'], Settings, () => setPlace('options'), place === 'options') : null}
      </nav>
      <div>
        <h1>{name}</h1>
        {place === 'info' ? children : place === 'options' ? options : <Export formats={formats} onExport={onExport} />}
      </div>
    </div>
  )
}
