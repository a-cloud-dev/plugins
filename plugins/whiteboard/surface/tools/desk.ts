import type { Guide } from '../model/arrange.ts'
import type { Point, Rect } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import type { Editor } from './editor.ts'

export type Marks = { box: Rect | null; guides: readonly Guide[]; target: string | null; rubbed: Point | null }
export type Press = { readonly at: Point; readonly screen: Point; readonly shift: boolean; readonly alt: boolean; readonly mod: boolean; readonly isTouch: boolean }
export type Gesture = { readonly move: (press: Press, all: readonly Press[]) => void; readonly end: (press: Press) => void; readonly cancel: () => void }

export type Desk = {
  readonly editor: Editor
  readonly marks: Marks
  readonly preview: (things: readonly Thing[]) => void
  readonly settle: () => void
}

export const noMarks = (): Marks => ({ box: null, guides: [], target: null, rubbed: null })

export function clear(desk: Desk): void {
  Object.assign(desk.marks, noMarks())
  desk.settle()
  desk.editor.stage.soon()
}
