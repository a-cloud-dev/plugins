import { ArrowUpRight, Circle, Eraser, Highlighter, MessageSquarePlus, Minus, PenLine, Square, Stamp, Strikethrough, Type, Underline } from 'lucide-react'
import { useWords, type Words } from '../../core/words.ts'
import { takeTool, useFrame, useHost, useMay } from '../host.ts'
import { PanelFrame } from './Panel.tsx'
import { ToolList, type Choice } from './ToolList.tsx'

const TEXT: readonly Choice[] = [
  { tool: 'note', words: ['Note', 'Notiz'], icon: MessageSquarePlus },
  { tool: 'highlight', words: ['Highlight', 'Hervorheben'], icon: Highlighter },
  { tool: 'underline', words: ['Underline', 'Unterstreichen'], icon: Underline },
  { tool: 'strike', words: ['Strike through', 'Durchstreichen'], icon: Strikethrough },
  { tool: 'text', words: ['Text', 'Text'], icon: Type },
]
const DRAW: readonly Choice[] = [
  { tool: 'draw', words: ['Free drawing', 'Frei zeichnen'], icon: PenLine },
  { tool: 'erase', words: ['Erase drawing', 'Zeichnung radieren'], icon: Eraser },
  { tool: 'line', words: ['Line', 'Linie'], icon: Minus },
  { tool: 'arrow', words: ['Arrow', 'Pfeil'], icon: ArrowUpRight },
  { tool: 'rectangle', words: ['Rectangle', 'Rechteck'], icon: Square },
  { tool: 'oval', words: ['Oval', 'Ellipse'], icon: Circle },
]

const STAMPS: readonly { name: string; words: Words; color: string }[] = [
  { name: 'Approved', words: ['Approved', 'Genehmigt'], color: '#1f9d55' },
  { name: 'NotApproved', words: ['Not approved', 'Nicht genehmigt'], color: '#d92d20' },
  { name: 'Draft', words: ['Draft', 'Entwurf'], color: '#1855ee' },
  { name: 'Final', words: ['Final', 'Endfassung'], color: '#1f9d55' },
  { name: 'Confidential', words: ['Confidential', 'Vertraulich'], color: '#d92d20' },
  { name: 'ForComment', words: ['For comment', 'Zur Stellungnahme'], color: '#1855ee' },
]

export function CommentPanel() {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const { stamp, tool } = useFrame((frame) => frame)
  return (
    <PanelFrame words={['Comment', 'Kommentieren']}>
      <ToolList label={['Text', 'Text']} choices={TEXT} off={!may} />
      <ToolList label={['Draw', 'Zeichnen']} choices={DRAW} off={!may} />
      <div className="tool-list" role="group" aria-label={say(['Stamps', 'Stempel'])}>
        <h3>{say(['Stamps', 'Stempel'])}</h3>
        {STAMPS.map(({ name, words, color }) => (
          <button
            key={name}
            type="button"
            disabled={!may}
            aria-pressed={tool === 'stamp' && stamp.name === name}
            onClick={() => {
              host.frame.set({ stamp: { name, color } })
              takeTool(host, 'stamp')
            }}
          >
            <Stamp size={18} strokeWidth={1.75} color={color} aria-hidden />
            {say(words)}
          </button>
        ))}
      </div>
    </PanelFrame>
  )
}
