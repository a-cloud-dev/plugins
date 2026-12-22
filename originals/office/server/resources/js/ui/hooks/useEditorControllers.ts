import { useState } from 'react'
import type { Queries } from '../editor/model/formatState'
import { FormatStore } from '../editor/model/formatState'
import type { EngineSession } from '../editor/engine/session'
import { InputController } from '../editor/input/inputController'
import { PointerController } from '../editor/input/pointerController'
import { TilePainter } from '../editor/viewport/TilePainter'

export type EditorControllers = { format: FormatStore; input: InputController; pointer: PointerController; painter: TilePainter }

export function useEditorControllers(session: EngineSession, queries: Queries, readOnly: boolean, apple: boolean): EditorControllers {
  const [controllers] = useState(() => {
    const input = new InputController(session, { readOnly: () => readOnly, apple, collab: () => session.route !== null })
    return { format: new FormatStore(session, queries), input, pointer: new PointerController(session, undefined, () => input.flushTyping()), painter: new TilePainter(session) }
  })
  return controllers
}
