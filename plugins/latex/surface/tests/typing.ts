import { EditorSelection, EditorState, type Extension, type TransactionSpec } from '@codemirror/state'
import type { EditorView } from '@codemirror/view'

export type Typing = Pick<EditorView, 'state' | 'dispatch'>

const isSpec = (value: unknown): value is TransactionSpec => typeof value === 'object'

export function begun(source: string, extensions: Extension = []) {
  const from = source.indexOf('|')
  const to = source.lastIndexOf('|')
  const held = { state: EditorState.create({ doc: source.replaceAll('|', ''), selection: EditorSelection.range(from, to > from ? to - 1 : from), extensions }) }
  const view: Typing = {
    get state() {
      return held.state
    },
    dispatch: (...specs: readonly unknown[]) => void (held.state = held.state.update(...specs.filter(isSpec)).state),
  }
  const shown = () => {
    const { from: start, to: end } = held.state.selection.main
    const words = held.state.doc.toString()
    return start === end ? `${words.slice(0, start)}|${words.slice(start)}` : `${words.slice(0, start)}|${words.slice(start, end)}|${words.slice(end)}`
  }
  return { view, shown }
}
