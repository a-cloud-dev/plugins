import type { EngineSession } from '../engine/session'

export function runCommand(session: EngineSession, id: string, params: unknown = {}): Promise<boolean> {
  if (id === 'edit.undo') return session.undo()
  if (id === 'edit.redo') return session.redo()
  return session.run(id, params)
}
