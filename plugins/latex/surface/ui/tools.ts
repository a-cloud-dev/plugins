import { fact, select, text as field } from '@a-cloud/ui/surface'
import type { EditorView } from '@codemirror/view'
import { ChangeSet } from '@codemirror/state'
import { count, reached, sum } from '../core/counting.ts'
import { said, type Words } from '../core/words.ts'
import { hereIn, inLine, list, mark, onOwnLine, packageChange, pictureWords, setHeading, tableWords } from '../editor/inserting.ts'
import { factsOf } from '../editor/scan.ts'
import { intoFirst } from '../rich/gridded.ts'
import type { Around } from './around.ts'

const PICTURES = /\.(png|jpe?g|pdf|eps)$/i
const REST_MS = 120
const WIDE = { '0.4': ['Small', 'Klein'], '0.7': ['Medium', 'Mittel'], '1': ['As wide as the text', 'So breit wie der Text'] } as const

export class Tools {
  private readonly around: Around
  private waiting: ReturnType<typeof setTimeout> | undefined

  constructor(around: Around) {
    this.around = around
  }

  private readonly say = (words: Words): string => said(words, this.around.work.surface.theme.locale)

  readonly tellHere = (): void => {
    const { work } = this.around
    if (!work.seen.get().isRich) return
    clearTimeout(this.waiting)
    this.waiting = setTimeout(() => work.editor && work.surface.send('here', hereIn(work.editor.state)), REST_MS)
  }

  async run(id: string, value: string): Promise<void> {
    const view = this.around.work.editor
    if (id === 'count') return this.count()
    if (!view || view.state.readOnly) return
    const acts: Record<string, () => void | Promise<void>> = {
      heading: () => setHeading(view, value || 'text'),
      bold: () => mark(view, 'bold'),
      italic: () => mark(view, 'italic'),
      itemize: () => list(view, 'itemize'),
      enumerate: () => list(view, 'enumerate'),
      note: () => inLine(view, '\\footnote{', '}'),
      formula: () => (value === 'own' ? onOwnLine(view, '\\[\n  \n\\]', 5) : inLine(view, '$', '$')),
      table: () => this.table(view, value),
      picture: () => this.picture(view),
      cite: () => this.cite(view),
      ref: () => this.refer(view),
      link: () => this.link(view),
    }
    await acts[id]?.()
    if (id !== 'table') view.focus()
  }

  private needs(name: string): void {
    const { work } = this.around
    const main = work.at(work.seen.get().main)
    const doc = main && work.text(main.id)
    if (!main || !doc) return
    const hasIt = work.sources().some((one) => 'text' in one && /\.(tex|sty|cls)$/i.test(one.path) && packageChange(one.text.toString(), name) === null)
    const change = hasIt ? null : packageChange(doc.toString(), name)
    if (change) work.write(main.id, ChangeSet.of({ from: change.at, insert: change.words }, doc.length))
  }

  private table(view: EditorView, value: string): void {
    const [columns = 3, rows = 3] = value.split('x').map(Number)
    const words = `${tableWords(columns || 3, rows || 3)}\n`
    intoFirst(() => onOwnLine(view, words))
  }

  private async picture(view: EditorView): Promise<void> {
    const { work, tell } = this.around
    const paths = work.seen.get().entries.flatMap(({ path, kind }) => (kind === 'file' && PICTURES.test(path) ? [path] : []))
    if (paths.length === 0) return tell(this.say(['There is no picture in this project yet. Bring one into the files first.', 'In diesem Projekt liegt noch kein Bild. Hol zuerst eines in die Dateien.']))
    const answer = await work.surface.dialog({
      title: this.say(['Insert a picture', 'Bild einfügen']),
      confirm: this.say(['Insert', 'Einfügen']),
      fields: {
        path: select(this.say(['Picture', 'Bild']), Object.fromEntries(paths.map((path) => [path, path]))),
        wide: select(this.say(['Width', 'Breite']), { '0.4': this.say(WIDE['0.4']), '0.7': this.say(WIDE['0.7']), '1': this.say(WIDE['1']) }, { value: '0.7' }),
        caption: field(this.say(['Caption', 'Bildunterschrift']), { maxLength: 500 }),
      },
    })
    if (!answer) return
    const { path, wide, caption } = answer.values
    onOwnLine(view, `${pictureWords(path, wide, caption.trim())}\n`)
    this.needs('graphicx')
  }

  private async choose(title: Words, label: Words, choices: Record<string, string>): Promise<string | null> {
    const answer = await this.around.work.surface.dialog({ title: this.say(title), confirm: this.say(['Insert', 'Einfügen']), fields: { chosen: select(this.say(label), choices) } })
    return answer?.values.chosen ?? null
  }

  private async cite(view: EditorView): Promise<void> {
    const { work, tell } = this.around
    const sources = work.facts().flatMap((facts) => facts.sources)
    if (sources.length === 0) return tell(this.say(['There are no sources yet. They stand in a .bib file.', 'Es gibt noch keine Quellen. Sie stehen in einer .bib-Datei.']))
    const key = await this.choose(['Insert a source', 'Quelle einfügen'], ['Source', 'Quelle'], Object.fromEntries(sources.map(({ key: name, author, year, title }) => [name, [author, year, title].filter(Boolean).join(', ') || name])))
    if (key) inLine(view, `\\cite{${key}}`, '')
  }

  private async refer(view: EditorView): Promise<void> {
    const { work, tell } = this.around
    const labels = work.facts().flatMap((facts) => facts.labels)
    if (labels.length === 0) return tell(this.say(['Nothing has a name yet. Give a heading, a picture or a formula one with \\label.', 'Noch hat nichts einen Namen. Gib einer Überschrift, einem Bild oder einer Formel einen mit \\label.']))
    const name = await this.choose(['Insert a reference', 'Verweis einfügen'], ['Points to', 'Zeigt auf'], Object.fromEntries(labels.map((one) => [one.name, one.name])))
    if (name) inLine(view, `\\ref{${name}}`, '')
  }

  private async link(view: EditorView): Promise<void> {
    const { from, to } = view.state.selection.main
    const answer = await this.around.work.surface.dialog({
      title: this.say(['Insert a link', 'Link einfügen']),
      confirm: this.say(['Insert', 'Einfügen']),
      fields: { address: field(this.say(['Address', 'Adresse']), { required: true, example: 'https://example.org' }), words: field(this.say(['Words', 'Text']), { value: view.state.sliceDoc(from, to) }) },
    })
    if (!answer) return
    const address = answer.values.address.trim().replace(/[%#]/g, '\\$&')
    const insert = answer.values.words.trim() ? `\\href{${address}}{${answer.values.words.trim()}}` : `\\url{${address}}`
    view.dispatch({ changes: { from, to, insert }, selection: { anchor: from + insert.length }, userEvent: 'input' })
    this.needs('hyperref')
  }

  private async count(): Promise<void> {
    const { work } = this.around
    const docs = reached(work.seen.get().main, (path) => {
      const entry = work.at(path)
      const doc = entry && work.text(entry.id)
      return doc && { doc, inputs: factsOf(path, doc).inputs }
    })
    const all = sum(docs.map((doc) => count(doc.toString())))
    const number = (value: number) => value.toLocaleString(work.surface.theme.locale)
    const { state } = work.editor ?? {}
    const chosen = state && !state.selection.main.empty ? count(state.sliceDoc(state.selection.main.from, state.selection.main.to)) : null
    await work.surface.dialog({
      title: this.say(['Words', 'Wörter']),
      description: this.say(['The whole document, without commands, comments and sources.', 'Das ganze Dokument, ohne Befehle, Kommentare und Quellen.']),
      fields: {
        text: fact(this.say(['In the text', 'Im Text']), number(all.text)),
        headings: fact(this.say(['In headings', 'In Überschriften']), number(all.headings)),
        captions: fact(this.say(['In captions', 'In Bildunterschriften']), number(all.captions)),
        notes: fact(this.say(['In footnotes', 'In Fußnoten']), number(all.notes)),
        formulas: fact(this.say(['Formulas', 'Formeln']), number(all.formulas)),
        signs: fact(this.say(['Characters in the text, with spaces', 'Zeichen im Text, mit Leerzeichen']), number(all.signs)),
        ...(chosen ? { chosen: fact(this.say(['Words in the selection', 'Wörter in der Auswahl']), number(chosen.text + chosen.headings + chosen.captions + chosen.notes)) } : {}),
      },
    })
  }
}
