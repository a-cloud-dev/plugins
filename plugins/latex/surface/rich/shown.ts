import { StateField, type EditorState, type Range, type TransactionSpec } from '@codemirror/state'
import { Decoration, EditorView, type DecorationSet } from '@codemirror/view'
import { kin, openFront, type Kin } from './around.ts'
import { Gridded } from './gridded.ts'
import { closing, read, type Part } from './reading.ts'
import { Formula, FrontCard, Picture, Sign, Tag, type Front } from './widgets.ts'

type Rich = { parts: readonly Part[]; isFrontOpen: boolean; drawn: DecorationSet; solid: DecorationSet }
type Sheet = { all: Range<Decoration>[]; solid: Range<Decoration>[]; end: number }

const LISTS = /^(itemize|enumerate|description|document)$/
const FRAMES: Record<string, readonly [string, string]> = {
  figure: ['Picture', 'Bild'], table: ['Table', 'Tabelle'], abstract: ['Abstract', 'Zusammenfassung'], center: ['Centred', 'Zentriert'], quote: ['Quote', 'Zitat'], theorem: ['Theorem', 'Satz'], proof: ['Proof', 'Beweis'], frame: ['Slide', 'Folie'], block: ['Box', 'Kasten'], columns: ['Columns', 'Spalten'], column: ['Column', 'Spalte'], lemma: ['Lemma', 'Lemma'], definition: ['Definition', 'Definition'], corollary: ['Corollary', 'Folgerung'], example: ['Example', 'Beispiel'], verbatim: ['Code', 'Code'], tikzpicture: ['Drawing', 'Zeichnung'],
}
const ASIDES: Record<string, readonly [string, string]> = { maketitle: ['Title', 'Titel'], titlepage: ['Title', 'Titel'], pause: ['Pause', 'Pause'], tableofcontents: ['Contents', 'Inhalt'], newpage: ['New page', 'Neue Seite'], clearpage: ['New page', 'Neue Seite'], appendix: ['Appendix', 'Anhang'], printbibliography: ['Sources', 'Quellen'] }
const NEAR = 200
const gone = Decoration.replace({})

function frontOf(state: EditorState, to: number): Front[] {
  const source = state.sliceDoc(0, to)
  return (['title', 'author', 'date'] as const).flatMap((part) => {
    const found = new RegExp(`^[^%\\n]*\\\\${part}(?:\\[[^\\]]*\\])?\\{`, 'm').exec(source)
    if (!found) return []
    const from = found.index + found[0].length
    const end = closing(source, from)
    const words = source.slice(from, end)
    return end < 0 || words.includes('\n') ? [] : [{ part, from, to: end, words }]
  })
}

const touches = (state: EditorState, from: number, to: number): boolean => state.selection.ranges.some((one) => one.to > from && one.from < to)

function chipWords(part: Extract<Part, { kind: 'chip' }>, around: Kin): string {
  if (part.of !== 'cite') return part.value
  const sources = new Map(around.facts().flatMap((facts) => facts.sources.map((one) => [one.key, one])))
  return part.value.split(',').map((key) => {
    const found = sources.get(key.trim())
    const name = found?.author.split(' and ')[0]?.split(',')[0]?.trim()
    return found && name ? `${name} ${found.year}`.trim() : key.trim()
  }).join('; ')
}

class Drawing {
  private readonly sheet: Sheet = { all: [], solid: [], end: 0 }
  private hasTitle = false

  constructor(
    private readonly state: EditorState,
    private readonly around: Kin,
    private readonly isFrontOpen: boolean,
  ) {}

  draw(parts: readonly Part[]): Pick<Rich, 'drawn' | 'solid'> {
    for (const part of parts) if (part.from >= this.sheet.end) this.part(part)
    this.gaps()
    return { drawn: Decoration.set(this.sheet.all, true), solid: Decoration.set(this.sheet.solid, true) }
  }

  private gaps(): void {
    const { doc, selection } = this.state
    const { head } = selection.main
    let at = 0
    for (const words of doc.iterLines()) {
      if (words === '' && head !== at) this.sheet.all.push(Decoration.line({ class: 'rich-gap' }).range(at))
      at += words.length + 1
    }
  }

  private put(from: number, to: number, decoration: Decoration): void {
    if (to > from || decoration.spec.widget === undefined) this.sheet.all.push(decoration.range(from, to))
  }

  private hide(from: number, to: number): void {
    if (to <= from) return
    this.sheet.all.push(gone.range(from, to))
    this.sheet.solid.push(gone.range(from, to))
  }

  private line(at: number, name: string): void {
    this.sheet.all.push(Decoration.line({ class: name }).range(this.state.doc.lineAt(at).from))
  }

  private alone(from: number, to: number): [number, number] | null {
    const first = this.state.doc.lineAt(from)
    const last = this.state.doc.lineAt(to)
    return this.state.sliceDoc(first.from, from).trim() === '' && this.state.sliceDoc(to, last.to).trim() === '' ? [first.from, last.to] : null
  }

  private whole(from: number, to: number, widget: Decoration['spec']['widget']): void {
    const lines = this.alone(from, to)
    if (lines) this.put(...lines, Decoration.replace({ widget, block: true }))
    else this.put(from, to, Decoration.replace({ widget }))
    this.sheet.end = lines?.[1] ?? to
  }

  private around_(from: number, to: number, [first, last]: [number, number], name: string): void {
    this.hide(from, first)
    if (last > first) this.put(first, last, Decoration.mark({ class: name }))
    this.hide(last, to)
  }

  private part(part: Part): void {
    const { from, to } = part
    if (part.kind === 'heading' || part.kind === 'mark' || part.kind === 'caption' || part.kind === 'note') {
      if (part.kind === 'heading') this.line(from, `rich-heading rich-heading-${part.level}`)
      if (part.kind === 'caption') this.line(from, 'rich-caption')
      return this.around_(from, to, part.inner, part.kind === 'mark' ? `rich-${part.style}` : `rich-${part.kind}`)
    }
    if (part.kind === 'comment') return this.put(from, to, Decoration.mark({ class: 'rich-comment', attributes: { spellcheck: 'false' } }))
    if (part.kind === 'item') return this.item(part)
    if (part.kind === 'front') return this.front(to)
    if (part.kind === 'frame') return this.frame(part)
    if (touches(this.state, from, to)) return
    if (part.kind === 'formula') return part.isBlock ? this.whole(from, to, new Formula(part.body, true, this.around.macros())) : this.put(from, to, Decoration.replace({ widget: new Formula(part.body, false, this.around.macros()) }))
    if (part.kind === 'table') return this.whole(from, to, new Gridded(this.state.sliceDoc(from, to)))
    if (part.kind === 'picture') return this.put(from, to, Decoration.replace({ widget: new Picture(part.path) }))
    if (part.kind === 'chip') return this.put(from, to, Decoration.replace({ widget: new Tag(part.of, chipWords(part, this.around), part.value) }))
    if (part.kind === 'sign') return this.put(from, to, Decoration.replace({ widget: new Sign(part.shown) }))
    const name = this.state.sliceDoc(from + 1, to).replace('*', '')
    const words = ASIDES[name]
    if (words && !(name === 'maketitle' && this.hasTitle)) return this.put(from, to, Decoration.replace({ widget: new Tag('aside', this.around.say(words)) }))
    const lines = this.alone(from, to)
    if (!lines) return this.put(from, to, gone)
    if (touches(this.state, lines[0] - 1, lines[1] + 1)) return
    this.line(from, 'rich-thin')
    this.put(...lines, gone)
  }

  private item({ from, to, depth, number }: Extract<Part, { kind: 'item' }>): void {
    const line = this.state.doc.lineAt(from)
    this.line(from, `rich-item rich-item-${Math.min(depth, 4)}`)
    const start = this.state.sliceDoc(line.from, from).trim() === '' ? line.from : from
    this.sheet.all.push(Decoration.replace({ widget: new Sign(number === null ? '•' : `${number}.`, 'rich-bullet') }).range(start, to))
    this.sheet.solid.push(gone.range(start, to))
  }

  private front(to: number): void {
    if (this.isFrontOpen) return
    const { doc } = this.state
    const last = doc.lineAt(to)
    const front = frontOf(this.state, to)
    this.hasTitle = front.some(({ part }) => part === 'title')
    this.put(0, last.to, Decoration.replace({ widget: new FrontCard(front, last.number), block: true }))
    this.sheet.solid.push(gone.range(0, last.to))
    this.sheet.end = last.to
  }

  private frame({ from, to, name, opens }: Extract<Part, { kind: 'frame' }>): void {
    const lines = this.alone(from, to)
    if (lines && touches(this.state, lines[0] - 1, lines[1] + 1)) return this.line(from, 'rich-frame')
    if (!lines && touches(this.state, from, to)) return
    const [first, last] = lines ?? [from, to]
    if (lines) this.line(from, LISTS.test(name) || !opens ? 'rich-frame rich-thin' : 'rich-frame')
    const known = FRAMES[name.replace('*', '')]
    if (opens && !LISTS.test(name)) this.put(first, last, Decoration.replace({ widget: new Tag('frame', known ? this.around.say(known) : name) }))
    else this.put(first, last, gone)
  }
}

function drawnFor(state: EditorState, parts: readonly Part[], isFrontOpen: boolean): Rich {
  const around = state.facet(kin)
  if (!around) return { parts, isFrontOpen, drawn: Decoration.none, solid: Decoration.none }
  return { parts, isFrontOpen, ...new Drawing(state, around, isFrontOpen).draw(parts) }
}

export const shown = StateField.define<Rich>({
  create: (state) => drawnFor(state, read(state.doc.toString()), false),
  update(before, transaction) {
    const { docChanged, state, selection } = transaction
    const front = before.parts.find(({ kind }) => kind === 'front')
    const isLeft = selection !== undefined && front !== undefined && state.selection.main.from > front.to
    const isFrontOpen = transaction.effects.reduce((now, effect) => (effect.is(openFront) ? effect.value : now), before.isFrontOpen && !isLeft)
    if (!docChanged && !selection && isFrontOpen === before.isFrontOpen) return before
    return drawnFor(state, docChanged ? read(state.doc.toString()) : before.parts, isFrontOpen)
  },
  provide: (field) => [EditorView.decorations.from(field, ({ drawn }) => drawn), EditorView.atomicRanges.of((view) => view.state.field(field, false)?.solid ?? Decoration.none)],
})

export function pastFront({ doc, selection }: EditorState): TransactionSpec {
  const front = read(doc.toString()).find(({ kind }) => kind === 'front')
  if (!front || selection.main.from > front.to) return {}
  const next = Math.min(doc.length, doc.lineAt(front.to).to + 1)
  const title = /^\s*\\maketitle[ \t]*\n/.exec(doc.sliceString(next, next + NEAR))?.[0] ?? ''
  return { selection: { anchor: next + title.length } }
}
