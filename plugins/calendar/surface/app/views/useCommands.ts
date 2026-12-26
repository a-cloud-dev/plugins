import { useEffect } from 'react'
import { hear } from '@/host/link'
import { VIEW_ORDER, type ViewKind } from '../state/range'

export type Command = 'create' | 'today' | 'previous' | 'next' | 'goto' | 'findTime' | 'calendar' | 'side' | 'undo' | 'redo' | 'settings' | 'print' | 'shortcuts' | 'trash' | 'tasks'

export const viewNamed = (name: string | null): ViewKind | undefined => VIEW_ORDER.find((view) => view === name)

export function useCommands(run: Record<Command, () => void>, onView: (view: ViewKind) => void): void {
  useEffect(() =>
    hear<{ id: string }>('command', ({ id }) => {
      const view = viewNamed(id.replace('view:', ''))
      if (view) onView(view)
      else if (Object.hasOwn(run, id)) run[id as Command]()
    }),
  )
}
