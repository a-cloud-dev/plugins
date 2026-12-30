import { EditorView } from '@codemirror/view'
import { lineShown } from './proposal.ts'

export function toPlace(view: EditorView, head: number): void {
  const at = Math.min(head, view.state.doc.length)
  view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: 'center' }) })
}

export function toLine(view: EditorView, line: number, near: string): void {
  const { doc } = view.state
  const target = doc.line(Math.max(1, Math.min(lineShown(view.state, line), doc.lines)))
  const at = near ? target.text.indexOf(near.trim()) : -1
  toPlace(view, target.from + (at < 0 ? 0 : at + near.trim().length))
  view.focus()
}
