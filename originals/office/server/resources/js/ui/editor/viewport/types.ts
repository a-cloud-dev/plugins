import type { CaretBox, SelectionBox } from '../engine/types'

export type RemoteMark = {
  connection: string
  name: string
  color: string
  caret: CaretBox | null
  selection: readonly SelectionBox[]
}
