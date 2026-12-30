import { Annotation, EditorState, type Text } from '@codemirror/state'
import { remarking } from '../editor/choosing.ts'
import { marked } from '../editor/marked.ts'
import { others, othersIn, setOthers } from '../editor/others.ts'
import { facingAt, proposed, proposing } from '../editor/proposal.ts'
import { spots } from '../editor/spots.ts'
import { setup, type Look } from '../editor/setup.ts'
import { macrosOf, type Macros } from '../rich/formulas.ts'
import { Pictures } from '../rich/pictures.ts'
import { pastFront } from '../rich/shown.ts'
import { tongueOf } from '../rich/tongue.ts'
import type { Kin } from '../rich/around.ts'
import { mayRemark } from './given.ts'
import { said } from './words.ts'
import type { Workspace } from './workspace.ts'

export const isRichFile = (path: string): boolean => /\.(tex|ltx)$/i.test(path)

export type Place = { path: string; line: number }

export function placeOf(work: Workspace): Place | null {
  const entry = work.entry(work.seen.get().active)
  if (!entry || !work.editor) return null
  const { state } = work.editor
  const doc = proposed(state)?.base ?? state.doc
  return { path: entry.path, line: doc.lineAt(work.based(state.selection.main.head)).number }
}

const mayType = ({ seen, room }: Workspace): boolean => (seen.get().isSuggesting ? mayRemark(seen.get()) : room.mayWrite)

export function showPeople({ people, room, editor }: Workspace, shown: string | null): void {
  const there = othersIn(people.get()).filter(({ file, seat }) => file === shown && seat !== room.seat).map((one) => ({ ...one, from: facingAt(editor?.state, one.from), to: facingAt(editor?.state, one.to) }))
  editor?.dispatch({ effects: setOthers.of(there) })
}

export const theirs = Annotation.define<boolean>()

export class Drafts {
  private readonly pictures: Pictures
  private macros: Macros = {}
  private readonly work: Workspace

  constructor(work: Workspace) {
    this.work = work
    this.pictures = new Pictures((blob) => work.surface.read(blob), work.surface.assets)
  }

  kin(id: string): Kin | null {
    const { seen, surface } = this.work
    const { isRich, isSuggesting } = seen.get()
    if (!isRich || !isRichFile(this.work.entry(id)?.path ?? '')) return null
    return {
      assets: surface.assets,
      facts: () => this.work.facts(),
      macros: () => this.allMacros(),
      picture: (path) => this.pictures.find(seen.get().entries, path),
      open: (name) => this.work.go(/\.\w+$/.test(name) ? name : `${name}.tex`, 1),
      say: (words) => said(words, surface.theme.locale),
      tongue: this.tongue(),
      mayWrite: this.work.room.mayWrite || isSuggesting,
    }
  }

  private tongue(): string {
    return tongueOf(this.work.text(this.work.at(this.work.seen.get().main)?.id ?? '')?.toString() ?? '')
  }

  look(id: string): Look {
    return { kin: this.kin(id), tongue: isRichFile(this.work.entry(id)?.path ?? '') ? this.tongue() : null }
  }

  private allMacros(): Macros {
    const all: Macros = {}
    for (const { id, path, kind } of this.work.seen.get().entries) {
      const doc = kind === 'text' && /\.(tex|ltx|sty|cls)$/i.test(path) ? this.work.text(id) : undefined
      if (doc) Object.assign(all, macrosOf(doc))
    }
    const isSame = JSON.stringify(all) === JSON.stringify(this.macros)
    if (!isSame) this.macros = all
    return this.macros
  }

  begun(id: string, doc: Text): EditorState {
    const { work } = this
    const { locale } = work.surface.theme
    const seen = work.seen.get()
    const project = { facts: () => work.facts(), entries: () => work.seen.get().entries, file: id, hasDoi: () => work.seen.get().hasDoi, sourcing: () => (mayType(work) ? work.sourcing : null) }
    const held = seen.isSuggesting ? work.proposing.begin(id, doc) : null
    const wanted = this.look(id)
    const state = EditorState.create({
      doc: held?.total.apply(held.base) ?? doc,
      extensions: [EditorState.changeFilter.of((change) => !change.docChanged || change.annotation(theirs) === true || (mayType(work) && !work.room.leftOver.includes(id))), setup(project, locale, work.room.mayWrite || seen.isSuggesting, wanted), proposing(held), spots, others, marked(work.talk.choose), mayRemark(seen) ? remarking(locale, work.talk.begin) : []],
    })
    return wanted.kin ? state.update(pastFront(state)).state : state
  }
}
