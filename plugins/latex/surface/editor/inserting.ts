import { EditorSelection, type ChangeSpec, type EditorState, type Text } from '@codemirror/state'
import type { EditorView } from '@codemirror/view'
import { isFormula } from './checking.ts'
import { read, type Part, type Style } from '../rich/reading.ts'

type Editing = Pick<EditorView, 'state' | 'dispatch'>

type Wrapped = Extract<Part, { inner: [number, number] }>

export const HEADINGS = ['chapter', 'section', 'subsection', 'subsubsection', 'paragraph'] as const
const COMMANDS: Record<string, string> = { bold: 'textbf', italic: 'emph', code: 'texttt' }

export type Here = { heading: string; bold: boolean; italic: boolean; code: boolean; list: string }

const partsNear = (state: EditorState): { parts: Part[]; start: number } => {
  const { from, to } = state.selection.main
  const first = state.doc.lineAt(from)
  const last = state.doc.lineAt(to)
  return { parts: read(state.sliceDoc(first.from, last.to)), start: first.from }
}

const within = (state: EditorState, isIt: (part: Wrapped) => boolean): Wrapped | undefined => {
  const { parts, start } = partsNear(state)
  const { from, to } = state.selection.main
  return parts.flatMap((part): Wrapped[] => {
    if (!('inner' in part) || !isIt(part) || state.sliceDoc(part.from + start, part.from + start + 1) !== '\\') return []
    const moved: Wrapped = { ...part, from: part.from + start, to: part.to + start, inner: [part.inner[0] + start, part.inner[1] + start] }
    return moved.from <= from && to <= moved.to ? [moved] : []
  }).at(-1)
}

export function hereIn(state: EditorState): Here {
  const heading = within(state, ({ kind }) => kind === 'heading')
  const has = (style: Style) => within(state, (part) => part.kind === 'mark' && part.style === style) !== undefined
  const name = heading ? (/^\\([a-z]+)/.exec(state.sliceDoc(heading.from, heading.to))?.[1] ?? '') : 'text'
  return { heading: name, bold: has('bold'), italic: has('italic'), code: has('code'), list: listAt(state)?.name ?? '' }
}

export function mark(view: Editing, style: 'bold' | 'italic' | 'code'): void {
  const { state } = view
  const found = within(state, (part) => part.kind === 'mark' && part.style === style)
  const { from, to } = state.selection.main
  if (found) {
    const back = found.inner[0] - found.from
    return view.dispatch({ changes: [{ from: found.from, to: found.inner[0] }, { from: found.inner[1], to: found.to }], selection: { anchor: Math.max(found.from, from - back), head: Math.max(found.from, to - back) }, userEvent: 'input' })
  }
  const before = `\\${COMMANDS[style] ?? 'emph'}{`
  view.dispatch({ changes: [{ from, insert: before }, { from: to, insert: '}' }], selection: EditorSelection.range(from + before.length, to + before.length), userEvent: 'input' })
}

export function setHeading(view: Editing, name: string): void {
  const { state } = view
  const found = within(state, ({ kind }) => kind === 'heading')
  const head = state.selection.main.head
  if (found) {
    const [first, last] = found.inner
    const insert = name === 'text' ? '' : `\\${name}{`
    const changes: ChangeSpec = name === 'text' ? [{ from: found.from, to: first }, { from: last, to: found.to }] : { from: found.from, to: first, insert }
    return view.dispatch({ changes, selection: { anchor: Math.max(found.from, found.from + insert.length + Math.min(last, Math.max(first, head)) - first) }, userEvent: 'input' })
  }
  if (name === 'text') return
  const line = state.doc.lineAt(head)
  const before = `\\${name}{`
  view.dispatch({ changes: [{ from: line.from, insert: before }, { from: line.to, insert: '}' }], selection: { anchor: head + before.length }, userEvent: 'input' })
}

type List = { name: string; begin: [number, number]; end: [number, number] }

function listAt(state: EditorState): List | null {
  const { head } = state.selection.main
  const open: List[] = []
  let found: List | null = null
  const source = state.doc.toString()
  for (const one of source.matchAll(/\\(begin|end)\{(itemize|enumerate)\}/g)) {
    const place: [number, number] = [one.index, one.index + one[0].length]
    if (one[1] === 'begin') open.push({ name: one[2] ?? '', begin: place, end: place })
    else {
      const last = open.pop()
      if (last && last.begin[1] <= head && head <= place[0] && !found) found = { ...last, end: place }
    }
    if (one.index > head && open.length === 0) break
  }
  return found
}

export function list(view: Editing, name: 'itemize' | 'enumerate'): void {
  const { state } = view
  const found = listAt(state)
  if (found) {
    if (found.name !== name) return view.dispatch({ changes: [{ from: found.begin[0], to: found.begin[1], insert: `\\begin{${name}}` }, { from: found.end[0], to: found.end[1], insert: `\\end{${name}}` }], userEvent: 'input' })
    const inner = state.sliceDoc(found.begin[1], found.end[0]).replace(/^[ \t]*\\item[ \t]?/gm, '').trim()
    return view.dispatch({ changes: { from: found.begin[0], to: found.end[1], insert: inner }, selection: { anchor: found.begin[0] + inner.length }, userEvent: 'input' })
  }
  const first = state.doc.lineAt(state.selection.main.from)
  const last = state.doc.lineAt(state.selection.main.to)
  const items = state.sliceDoc(first.from, last.to).split('\n').filter((line, at) => at === 0 || line.trim() !== '').map((line) => `  \\item ${line.trim()}`).join('\n')
  const insert = `\\begin{${name}}\n${items}\n\\end{${name}}`
  view.dispatch({ changes: { from: first.from, to: last.to, insert }, selection: { anchor: first.from + insert.length - `\n\\end{${name}}`.length }, scrollIntoView: true, userEvent: 'input' })
}

export function inLine(view: Editing, before: string, after: string): void {
  const { from, to } = view.state.selection.main
  view.dispatch({ changes: [{ from, insert: before }, { from: to, insert: after }], selection: EditorSelection.range(from + before.length, to + before.length), scrollIntoView: true, userEvent: 'input' })
}

export function putSymbol(view: Editing, command: string): void {
  const { state } = view
  const { from, to } = state.selection.main
  const isIn = isFormula(state.sliceDoc(0, from))
  const next = state.sliceDoc(to, to + 1)
  const open = command.endsWith('{}') ? command.length - 1 : -1
  const words = `${command}${/[A-Za-z]$/.test(command) && isIn && /^[A-Za-z]?$/.test(next) ? ' ' : ''}`
  const insert = isIn ? words : `$${words}$`
  const cursor = open < 0 ? insert.length : open + Number(!isIn)
  view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + cursor }, scrollIntoView: true, userEvent: 'input' })
}

export function ownLine(doc: Text, at: number, words: string): { from: number; to: number; insert: string } {
  const line = doc.lineAt(Math.min(at, doc.length))
  const isEmpty = line.text.trim() === ''
  const before = isEmpty ? '' : '\n'
  const next = line.number < doc.lines ? '' : '\n'
  return { from: isEmpty ? line.from : line.to, to: line.to, insert: `${before}${words}${next}` }
}

export function onOwnLine(view: Editing, words: string, cursor = words.length): void {
  const { doc, selection } = view.state
  const changes = ownLine(doc, selection.main.to, words)
  view.dispatch({ changes, selection: { anchor: changes.from + changes.insert.indexOf(words) + cursor }, scrollIntoView: true, userEvent: 'input' })
}

export function insteadOnOwnLine(view: Editing, words: string): void {
  const { doc, selection } = view.state
  const { from, to, empty } = selection.main
  if (empty) return onOwnLine(view, words)
  const [first, last] = [doc.lineAt(from), doc.lineAt(to)]
  const isFirst = doc.sliceString(first.from, from).trim() === ''
  const isLast = doc.sliceString(to, last.to).trim() === ''
  const start = isFirst ? first.from : from
  const insert = `${isFirst ? '' : '\n'}${words}${isLast && last.number < doc.lines ? '' : '\n'}`
  view.dispatch({ changes: { from: start, to: isLast ? last.to : to, insert }, selection: { anchor: start + insert.length }, scrollIntoView: true, userEvent: 'input.paste' })
}

export const pictureWords = (path: string, wide: string, caption: string): string =>
  ['\\begin{figure}[ht]', '  \\centering', `  \\includegraphics[width=${wide}\\textwidth]{${path}}`, ...(caption ? [`  \\caption{${caption}}`] : []), '\\end{figure}'].join('\n')

export function tableWords(columns: number, rows: number): string {
  const line = `  ${Array.from({ length: columns }, () => '').join(' & ').trim() || '~'} \\\\`
  return ['\\begin{table}[ht]', '  \\centering', `  \\begin{tabular}{${'l'.repeat(columns)}}`, '  \\hline', line, '  \\hline', ...Array.from({ length: Math.max(0, rows - 1) }, () => line), '  \\hline', '  \\end{tabular}', '\\end{table}'].join('\n')
}
