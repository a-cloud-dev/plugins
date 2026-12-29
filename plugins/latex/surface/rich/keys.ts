import type { EditorState } from '@codemirror/state'
import { keymap, type EditorView } from '@codemirror/view'
import type { Part } from './reading.ts'
import { shown } from './shown.ts'

type Edit = (view: Pick<EditorView, 'state' | 'dispatch'>) => boolean
type Wrapped = Extract<Part, { inner: [number, number] }>

const wraps = (state: EditorState): Wrapped[] => state.field(shown).parts.filter((part): part is Wrapped => 'inner' in part && state.sliceDoc(part.from, part.from + 1) === '\\')

const unwrap: Edit = (view) => {
  const { state } = view
  const { empty, head } = state.selection.main
  const found = empty ? wraps(state).find(({ inner, to }) => inner[0] === head || to === head) : undefined
  if (!found) return false
  const { from, to, inner } = found
  if (head === to && inner[1] > inner[0]) {
    view.dispatch({ changes: { from: inner[1] - 1, to: inner[1] }, selection: { anchor: inner[1] - 1 }, userEvent: 'delete.backward' })
    return true
  }
  view.dispatch({ changes: [{ from, to: inner[0] }, { from: inner[1], to }], selection: { anchor: from }, userEvent: 'delete.backward' })
  return true
}

const leaveHeading: Edit = (view) => {
  const { state } = view
  const { empty, head } = state.selection.main
  const found = empty ? wraps(state).find(({ kind, inner }) => (kind === 'heading' || kind === 'caption') && inner[0] <= head && head <= inner[1]) : undefined
  if (!found) return false
  const rest = state.sliceDoc(head, found.inner[1])
  view.dispatch({ changes: { from: head, to: found.to, insert: `}\n${rest}` }, selection: { anchor: head + 2 }, scrollIntoView: true, userEvent: 'input' })
  return true
}

const leaveList: Edit = (view) => {
  const { state } = view
  const line = state.doc.lineAt(state.selection.main.head)
  if (!state.selection.main.empty || !/^\s*\\item\s*$/.test(line.text) || line.number >= state.doc.lines) return false
  const next = state.doc.line(line.number + 1)
  if (!/^\s*\\end\{(itemize|enumerate|description)\}\s*$/.test(next.text)) return false
  view.dispatch({ changes: [{ from: line.from, to: next.from }, { from: next.to, insert: '\n' }], selection: { anchor: next.to + 1 - (next.from - line.from) }, scrollIntoView: true, userEvent: 'input' })
  return true
}

const LISTED = /^(\s*)\\item(?:<[^>]*>|\[[^\]]*\])?[ \t]*/

const nextItem: Edit = (view) => {
  const { state } = view
  const { empty, head } = state.selection.main
  const line = state.doc.lineAt(head)
  const found = LISTED.exec(line.text)
  if (!empty || !found || head < line.from + found[0].length || line.text.length === found[0].length) return false
  const insert = `\n${found[1] ?? ''}\\item `
  view.dispatch({ changes: { from: head, insert }, selection: { anchor: head + insert.length }, scrollIntoView: true, userEvent: 'input' })
  return true
}

const isInText = (state: EditorState, at: number): boolean => !state.field(shown).parts.some(({ kind, from, to }) => (kind === 'front' || kind === 'formula' || kind === 'table' || kind === 'comment') && from < at && at < to)

const nextParagraph: Edit = (view) => {
  const { state } = view
  const { empty, head } = state.selection.main
  const line = state.doc.lineAt(head)
  if (!empty || line.text.trim() === '' || /^\s*\\(begin|end)\{/.test(line.text) || !isInText(state, head) || inRaw(state, head)) return false
  if (head === line.from) return false
  view.dispatch({ changes: { from: head, insert: '\n\n' }, selection: { anchor: head + 2 }, scrollIntoView: true, userEvent: 'input' })
  return true
}

function inRaw(state: EditorState, head: number): boolean {
  const before = state.sliceDoc(Math.max(0, head - 20_000), head)
  const at = before.search(/\\begin\{(verbatim|lstlisting|minted|tikzpicture|Verbatim|filecontents)\*?\}(?![\s\S]*\\end\{\1\*?\})/)
  return at >= 0
}

const joinParagraph: Edit = (view) => {
  const { state } = view
  const { empty, head } = state.selection.main
  const line = state.doc.lineAt(head)
  if (!empty || head !== line.from || line.number < 3 || state.doc.line(line.number - 1).text.trim() !== '' || !isInText(state, head)) return false
  const before = state.doc.line(line.number - 2)
  if (before.text.trim() === '' || /^\s*\\(begin|end)\{/.test(before.text)) return false
  view.dispatch({ changes: { from: before.to, to: head }, selection: { anchor: before.to }, scrollIntoView: true, userEvent: 'delete.backward' })
  return true
}

export const richCommands: Record<'Backspace' | 'Enter', readonly Edit[]> = { Backspace: [unwrap, joinParagraph], Enter: [leaveHeading, leaveList, nextItem, nextParagraph] }
export const richKeys = keymap.of([...richCommands.Backspace.map((run) => ({ key: 'Backspace', run })), ...richCommands.Enter.map((run) => ({ key: 'Enter', run }))])
