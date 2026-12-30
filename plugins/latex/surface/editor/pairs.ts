import type { EditorState, Extension } from '@codemirror/state'
import { Decoration, EditorView, keymap, ViewPlugin, type Command, type DecorationSet, type ViewUpdate } from '@codemirror/view'

type Tag = { from: number; to: number; name: string; opens: boolean }

const TAGS = /\\(begin|end)\{([^}\n]+)\}/g
const FAR = 200_000
const mark = Decoration.mark({ class: 'cm-matchingBracket' })

function tagsIn(state: EditorState, from: number, to: number): Tag[] {
  return [...state.sliceDoc(from, to).matchAll(TAGS)].map((found) => ({ from: from + found.index, to: from + found.index + found[0].length, name: found[2] ?? '', opens: found[1] === 'begin' }))
}

export function partner(state: EditorState, at: number): [Tag, Tag] | null {
  const line = state.doc.lineAt(at)
  const own = tagsIn(state, line.from, line.to).find(({ from, to }) => from <= at && at <= to)
  if (!own) return null
  const others = own.opens ? tagsIn(state, own.to, Math.min(state.doc.length, own.to + FAR)) : tagsIn(state, Math.max(0, own.from - FAR), own.from).reverse()
  let depth = 0
  for (const tag of others) {
    if (tag.name !== own.name) continue
    if (tag.opens === own.opens) depth += 1
    else if (depth === 0) return [own, tag]
    else depth -= 1
  }
  return null
}

const marksOf = (state: EditorState): DecorationSet => {
  const found = partner(state, state.selection.main.head)
  return found ? Decoration.set(found.map(({ from, to }) => mark.range(from, to)), true) : Decoration.none
}

const shown = ViewPlugin.fromClass(
  class {
    marks: DecorationSet
    constructor(view: EditorView) {
      this.marks = marksOf(view.state)
    }
    update({ docChanged, selectionSet, state }: ViewUpdate): void {
      if (docChanged || selectionSet) this.marks = marksOf(state)
    }
  },
  { decorations: ({ marks }) => marks },
)

const closing: Command = (view) => {
  const { state } = view
  const { main } = state.selection
  const line = state.doc.lineAt(main.head)
  const found = /^(\s*).*\\begin\{([^}]+)\}(?:\[[^\]]*\]|\{[^}]*\})*\s*$/.exec(line.text)
  if (!main.empty || main.head !== line.to || !found || partner(state, line.from + line.text.lastIndexOf('\\begin'))) return false
  const [, indent = '', name = ''] = found
  const item = /^(itemize|enumerate)$/.test(name) ? '\\item ' : ''
  const insert = `\n${indent}\t${item}`
  view.dispatch({ changes: { from: main.head, insert: `${insert}\n${indent}\\end{${name}}` }, selection: { anchor: main.head + insert.length }, scrollIntoView: true, userEvent: 'input' })
  return true
}

const nextItem: Command = (view) => {
  const { state } = view
  const { main } = state.selection
  const line = state.doc.lineAt(main.head)
  const found = /^(\s*)\\item(?:\[[^\]]*\])?\s*(.*)$/.exec(line.text)
  if (!main.empty || !found || main.head !== line.to) return false
  const [, indent = '', words = ''] = found
  const insert = words === '' ? '' : `\n${indent}\\item `
  view.dispatch({ changes: { from: words === '' ? line.from : main.head, to: main.head, insert }, selection: { anchor: words === '' ? line.from : main.head + insert.length }, scrollIntoView: true, userEvent: 'input' })
  return true
}

export const environments: Extension = [shown, keymap.of([{ key: 'Enter', run: closing }, { key: 'Enter', run: nextItem }])]
