import { Highlighter, MessageSquarePlus, MousePointer2, PenLine, Signature, Type, type LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { openPanel, takeTool, useFrame, useHost, useMay, type Host } from './host.ts'
import type { Tool } from './model.ts'
import { LookPicker } from './LookPicker.tsx'
import { markOrTake } from './layers/Marks.tsx'

type Entry = { tool: Tool; words: Words; icon: LucideIcon; keys: string; also?: readonly Tool[] }

export const QUICK: readonly Entry[] = [
  { tool: 'select', words: ['Select', 'Auswählen'], icon: MousePointer2, keys: 'V', also: ['hand'] },
  { tool: 'note', words: ['Add a comment', 'Kommentar einfügen'], icon: MessageSquarePlus, keys: 'S' },
  { tool: 'highlight', words: ['Highlight', 'Hervorheben'], icon: Highlighter, keys: 'U', also: ['underline', 'strike'] },
  { tool: 'draw', words: ['Draw', 'Zeichnen'], icon: PenLine, keys: 'D', also: ['erase', 'rectangle', 'oval', 'line', 'arrow'] },
  { tool: 'text', words: ['Add text', 'Text einfügen'], icon: Type, keys: 'X' },
]

export const isTaken = (entry: Entry, tool: Tool): boolean => tool === entry.tool || entry.also?.includes(tool) === true

export function startSigning(host: Host): void {
  openPanel(host, 'sign')
  if (host.frame.get().signature) takeTool(host, 'sign')
  else host.frame.set({ dialog: 'signature' })
}

export function Quick() {
  const host = useHost()
  const say = useWords()
  const tool = useFrame((frame) => frame.tool)
  const may = useMay('comment')
  return (
    <div className="quick" role="toolbar" aria-orientation="vertical" aria-label={say(['Quick tools', 'Schnelle Werkzeuge'])}>
      {QUICK.map((entry) => (
        <IconButton key={entry.tool} icon={entry.icon} words={entry.words} keys={entry.keys} pressed={isTaken(entry, tool)} off={!may && entry.tool !== 'select'} onPress={() => markOrTake(host, entry.tool)} />
      ))}
      <IconButton icon={Signature} words={['Sign', 'Unterschreiben']} pressed={tool === 'sign'} off={!may} onPress={() => startSigning(host)} />
      <LookPicker />
    </div>
  )
}
