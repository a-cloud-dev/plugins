import type { Room } from '../live/room.ts'
import type { Board } from '../model/board.ts'

export function whenFirst(room: Room, board: Board, then: (isEmpty: boolean) => void): () => void {
  let isDecided = false
  const decide = (): void => {
    if (isDecided || room.store.get().state !== 'open' || !(room.members.leads || board.size > 0)) return
    isDecided = true
    then(board.size === 0)
  }
  const stops = [room.store.subscribe(decide), room.members.store.subscribe(decide)]
  decide()
  return () => stops.forEach((stop) => stop())
}
