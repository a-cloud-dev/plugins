import type { Workspace } from './workspace.ts'

export type Saving = 'saved' | 'saving' | 'offline' | 'read' | 'long' | 'refused'

export function savingOf({ room, seen, proposing }: Workspace): { saving: Saving; isLosing: boolean } {
  const { isDone: isStill, isOffline, isLosing } = room.state
  const { isReady, isSuggesting, isPages } = seen.get()
  if (isPages) return { saving: room.isAway ? 'offline' : 'saved', isLosing: false }
  const isDone = (isStill || !room.mayWrite) && !proposing.isWaiting
  const saving = !room.mayWrite && isReady && !isSuggesting ? 'read' : room.isRefused || proposing.isStuck ? 'refused' : isOffline ? 'offline' : room.isLong ? 'long' : isDone ? 'saved' : 'saving'
  return { saving, isLosing: (isLosing && !isDone) || proposing.isStuck }
}
