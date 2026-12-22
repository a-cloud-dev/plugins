import { useReducer } from 'react'
import { useRunWhen } from '@/ui/hooks/useRunWhen'
import { collabRoute, type useCollab } from '@/features/collab/light'
import type { CollabParticipant } from '@/types/api'
import type { EngineSession } from '@/ui/editor/engine/session'
import type { SaveController } from '../port/SaveController'
import type { BytesChange } from './bytesPort'

type Collab = ReturnType<typeof useCollab>
export type Phase = 'direct' | 'shared'

type Options = {
  session: EngineSession
  controller: SaveController<Uint8Array, BytesChange>
  collab: Collab
  autocorrect: boolean | null
  onWaiting: (by: string | null) => void
}

function othersIn(roster: readonly CollabParticipant[], you: string | null): number {
  return roster.filter((participant) => participant.connection !== you).length
}

export function useSharedMode({ session, controller, collab, autocorrect, onWaiting }: Options): Phase {
  const [phase, move] = useReducer((_: Phase, next: Phase) => next, 'direct')
  const you = collab.you?.connection ?? null
  const open = collab.status === 'live' || collab.status === 'offline' || collab.status === 'connecting'
  const together = open && othersIn(collab.roster, you) > 0
  useRunWhen(together && phase === 'direct', () => {
    move('shared')
    void session.setAutocorrect(false)
    controller.flush()
    session.routeThrough(collabRoute(collab, onWaiting))
    void controller.whenSettled().then(() => {
      if (controller.currentRevision() !== collab.currentRevision()) collab.rebase(controller.currentRevision())
    })
  })
  useRunWhen(!together && open && phase === 'shared', () => {
    void collab.drain().then(async () => {
      await collab.checkpoint()
      controller.adopt(collab.currentRevision())
      session.routeThrough(null)
      await session.run('caret.left', {})
      await session.run('caret.right', {})
      if (autocorrect !== null) void session.setAutocorrect(autocorrect)
      move('direct')
    })
  })
  useRunWhen(phase === 'direct' && collab.status === 'reset', () => collab.rebase(controller.currentRevision()))
  return phase
}
