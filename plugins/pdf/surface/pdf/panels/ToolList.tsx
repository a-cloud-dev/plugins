import type { LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../../core/words.ts'
import { pickTool, useFrame, useHost } from '../host.ts'
import type { Tool } from '../model.ts'

export type Choice = { tool: Tool; words: Words; icon: LucideIcon }

export function ToolList({ choices, off, label }: { choices: readonly Choice[]; off: boolean; label: Words }) {
  const host = useHost()
  const say = useWords()
  const tool = useFrame((frame) => frame.tool)
  return (
    <div className="tool-list" role="group" aria-label={say(label)}>
      <h3>{say(label)}</h3>
      {choices.map(({ tool: own, words, icon: Icon }) => (
        <button key={own} type="button" aria-pressed={tool === own} disabled={off} onClick={() => pickTool(host, tool === own ? 'select' : own)}>
          <Icon size={18} strokeWidth={1.75} aria-hidden />
          {say(words)}
        </button>
      ))}
    </div>
  )
}
