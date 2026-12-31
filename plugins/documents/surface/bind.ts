import '@a-cloud/ui/surface.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import './bind.css'
import { type Bind, Board } from './parts/board.ts'

export type { Bind } from './parts/board.ts'

export default function draw(surface: SurfaceArea<Bind>): void {
  const board = new Board(surface)
  surface.onData(() => void board.open())
  surface.onFiles(() => void board.open())
  surface.onFocus(() => board.focus())
  surface.onMessage(({ type }) => {
    if (type === 'undo') board.undo()
    if (type === 'each') board.each()
    if (type === 'larger') board.larger()
    if (type === 'empty' || type === 'marks') void board.look(type)
  })
  void board.open()
}
