import { StateEffect, StateField, type Extension, type Text } from '@codemirror/state'
import { Decoration, EditorView, ViewPlugin, type DecorationSet, type ViewUpdate } from '@codemirror/view'
import { Store } from '../core/store.ts'
import { read } from '../rich/reading.ts'

type Span = [number, number]

const PAUSE_MS = 400
const MOST = 1_000_000
const COMMAND = /\\(?:[A-Za-z@]+\*?|.)(?:\[[^\]\n]{0,500}\])*/g
const NAMING = /\\(?:[A-Za-z]*ref|[A-Za-z]*[cC]ite[A-Za-z]*|label|begin|end|input|include|includegraphics|includepdf|url|href|usepackage|documentclass|addbibresource|bibliography|bibliographystyle|pagestyle|thispagestyle|[vh]space|vskip|hskip|setcounter|addtocounter|setlength|addtolength|selectlanguage|foreignlanguage|textcolor|color|colorbox|gls|Gls|glspl|SI|si|num|qty|unit|index|hypersetup|graphicspath|resizebox|scalebox|parbox|minipage|usetikzlibrary)\*?(?:\[[^\]\n]{0,500}\])*\{[^}\n]{0,1000}\}/g

const RAW = /\\begin\{(verbatim|lstlisting|minted|comment|tikzpicture|Verbatim|filecontents)(\*?)\}/g

export const isSpelling = new Store(true)

function codeIn(source: string): Span[] {
  const code: Span[] = []
  RAW.lastIndex = 0
  for (let found = RAW.exec(source); found; found = RAW.exec(source)) {
    const end = source.indexOf(`\\end{${found[1]}${found[2]}}`, RAW.lastIndex)
    code.push([found.index, end < 0 ? source.length : end])
    if (end < 0) break
    RAW.lastIndex = end
  }
  return code
}

export function proseIn(source: string): Span[] {
  const off = codeIn(source)
  for (const part of read(source)) {
    if ('inner' in part) off.push([part.from, part.inner[0]], [part.inner[1], part.to])
    else if (part.kind !== 'table') off.push([part.from, part.to])
  }
  for (const shape of [NAMING, COMMAND]) for (const found of source.matchAll(shape)) off.push([found.index, found.index + found[0].length])
  const prose: Span[] = []
  let at = 0
  for (const [from, to] of off.toSorted((one, other) => one[0] - other[0])) {
    if (from > at) prose.push([at, from])
    at = Math.max(at, to)
  }
  if (at < source.length) prose.push([at, source.length])
  return prose
}

const mark = Decoration.mark({ attributes: { spellcheck: 'false' } })
const checked = StateEffect.define<DecorationSet>()

function silent(doc: Text): DecorationSet {
  const spans: Span[] = []
  let at = 0
  for (const [from, to] of doc.length > MOST ? [] : proseIn(doc.toString())) {
    if (from > at) spans.push([at, from])
    at = to
  }
  if (at < doc.length) spans.push([at, doc.length])
  return Decoration.set(spans.map(([from, to]) => mark.range(from, to)))
}

const field = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update: (held, { changes, effects }) => effects.find((effect) => effect.is(checked))?.value ?? held.map(changes),
  provide: (held) => EditorView.decorations.from(held),
})

const looking = ViewPlugin.define((view) => {
  const look = () => view.dispatch({ effects: checked.of(isSpelling.get() ? silent(view.state.doc) : Decoration.none) })
  let timer = setTimeout(look)
  const forget = isSpelling.subscribe(look)
  return {
    update({ docChanged }: ViewUpdate) {
      if (!docChanged || !isSpelling.get()) return
      clearTimeout(timer)
      timer = setTimeout(look, PAUSE_MS)
    },
    destroy: () => (clearTimeout(timer), forget()),
  }
})

export const spelling = (tongue: string): Extension => [field, looking, EditorView.contentAttributes.of(() => ({ ...(tongue ? { lang: tongue } : {}), spellcheck: String(isSpelling.get()) }))]
