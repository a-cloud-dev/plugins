import { ArrowUpRight, Circle, Eraser, Highlighter, MessageSquarePlus, Minus, PenLine, Square, Strikethrough, Type, Underline } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { useMay } from '../host.ts'
import { PanelFrame } from './Panel.tsx'
import { Stamps } from './Stamps.tsx'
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

export function CommentPanel() {
  const say = useWords()
  const may = useMay('comment')
  return (
    <PanelFrame words={['Comment', 'Kommentieren']}>
      <ToolList label={['Text', 'Text']} choices={TEXT} off={!may} />
      <ToolList label={['Draw', 'Zeichnen']} choices={DRAW} off={!may} />
      <Stamps />
    </PanelFrame>
  )
}
