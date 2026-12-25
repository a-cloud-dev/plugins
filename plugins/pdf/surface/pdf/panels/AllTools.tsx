import { Accessibility, Printer, EyeOff, Info, FileArchive, FileDiff, FileOutput, FilePlus2, Images, Lock, MessageSquareText, ScanText, PenLine, Ruler, Signature, TextCursorInput, type LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../../core/words.ts'
import { openPanel, useHost, type Panel } from '../host.ts'
import { PanelFrame } from './Panel.tsx'

const TOOLS: readonly { panel: Panel; words: Words; icon: LucideIcon; tone: string }[] = [
  { panel: 'edit', words: ['Edit', 'Bearbeiten'], icon: PenLine, tone: '#b42364' },
  { panel: 'comment', words: ['Comment', 'Kommentieren'], icon: MessageSquareText, tone: '#c98200' },
  { panel: 'pages', words: ['Organise pages', 'Seiten verwalten'], icon: Images, tone: '#1f9d55' },
  { panel: 'sign', words: ['Fill and sign', 'Ausfüllen und unterschreiben'], icon: Signature, tone: '#7a4fd6' },
  { panel: 'form', words: ['Prepare a form', 'Formular vorbereiten'], icon: TextCursorInput, tone: '#7a4fd6' },
  { panel: 'combine', words: ['Combine files', 'Dateien zusammenführen'], icon: FilePlus2, tone: '#1855ee' },
  { panel: 'export', words: ['Export', 'Exportieren'], icon: FileOutput, tone: '#0b8a8a' },
  { panel: 'scan', words: ['Recognise text', 'Text erkennen'], icon: ScanText, tone: '#0b8a8a' },
  { panel: 'measure', words: ['Measure', 'Messen'], icon: Ruler, tone: '#1f9d55' },
  { panel: 'compress', words: ['Make smaller', 'Verkleinern'], icon: FileArchive, tone: '#d9480f' },
  { panel: 'protect', words: ['Protect', 'Schützen'], icon: Lock, tone: '#1855ee' },
  { panel: 'redact', words: ['Redact', 'Schwärzen'], icon: EyeOff, tone: '#b42364' },
  { panel: 'compare', words: ['Compare', 'Vergleichen'], icon: FileDiff, tone: '#c98200' },
  { panel: 'press', words: ['Check for printing', 'Druck prüfen'], icon: Printer, tone: '#d9480f' },
  { panel: 'access', words: ['Accessibility', 'Barrierefreiheit'], icon: Accessibility, tone: '#1f9d55' },
]

export function AllTools() {
  const host = useHost()
  const say = useWords()
  return (
    <PanelFrame words={['All tools', 'Alle Werkzeuge']} back={false}>
      <ul className="all-tools">
        {TOOLS.map(({ panel, words, icon: Icon, tone }) => (
          <li key={panel}>
            <button type="button" onClick={() => openPanel(host, panel)}>
              <Icon size={20} strokeWidth={1.75} color={tone} aria-hidden />
              {say(words)}
            </button>
          </li>
        ))}
        <li>
          <button type="button" onClick={() => host.frame.set({ dialog: 'about' })}>
            <Info size={20} strokeWidth={1.75} aria-hidden />
            {say(['Properties', 'Eigenschaften'])}
          </button>
        </li>
      </ul>
    </PanelFrame>
  )
}
