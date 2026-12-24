import { useEffect } from 'react'
import { hear } from '@/host/link'

export type Command = 'create' | 'today' | 'findTime' | 'calendar' | 'settings' | 'print' | 'shortcuts'

export function useCommands(run: Record<Command, () => void>): void {
  useEffect(() => hear<{ id: Command }>('command', ({ id }) => run[id]()))
}
