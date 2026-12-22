import { useState, useSyncExternalStore } from 'react'
import { CommandPalette } from '@/ui/CommandPalette'
import type { EngineSession } from '../engine/session'
import { paletteGroups, type Runner } from '../model/commandModel'
import type { EditorLabels } from '../labels'

type Props = { session: EngineSession; runner: Runner; labels: EditorLabels; apple: boolean; open: boolean; onOpenChange: (open: boolean) => void }

export function EditorPalette({ session, runner, labels, apple, open, onOpenChange }: Props) {
  const commands = useSyncExternalStore(session.subscribe, session.commands)
  const [query, setQuery] = useState('')
  return (
    <CommandPalette
      open={open}
      onOpenChange={(next) => {
        if (!next) setQuery('')
        onOpenChange(next)
      }}
      title={labels.paletteTitle}
      placeholder={labels.palettePlaceholder}
      empty={labels.paletteEmpty}
      query={query}
      onQueryChange={setQuery}
      groups={open ? paletteGroups(commands, query, runner, apple) : []}
    />
  )
}
