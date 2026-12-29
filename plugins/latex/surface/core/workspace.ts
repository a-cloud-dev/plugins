import type { LiveMember, SurfaceArea } from '@a-cloud/ui/surface'
import { Annotation, ChangeSet, EditorState, Text, Transaction, type TransactionSpec } from '@codemirror/state'
import { EditorView } from '@codemirror/view'
import { redoDepth, undoDepth } from '@codemirror/commands'
import { remarking } from '../editor/choosing.ts'
import { marked } from '../editor/marked.ts'
import { others, othersIn, setOthers } from '../editor/others.ts'
import { factsOf, type Facts } from '../editor/scan.ts'
import { setup } from '../editor/setup.ts'
import type { Source } from '../tex/typesetter.ts'
import { given, mayRemark, mayWrite, type Entry, type Given } from './given.ts'
import { Asking } from './asking.ts'
import { Room } from './room.ts'
import { difference, type Arrived } from './shared.ts'
import { Store } from './store.ts'
import { Talk } from './talk.ts'

export type Saving = 'saved' | 'saving' | 'offline' | 'read'
export type Seen = Given & { active: string | null; saving: Saving; isLosing: boolean; canUndo: boolean; canRedo: boolean; turn: number; isReady: boolean }

const theirs = Annotation.define<boolean>()
const isShownKind = ({ kind }: Entry): boolean => kind !== 'folder'

export class Workspace {
  readonly surface: SurfaceArea
  readonly seen: Store<Seen>
  readonly people = new Store<readonly LiveMember[]>([])
  readonly room: Room
  readonly asking: Asking
  readonly talk = new Talk(this)
  private readonly states = new Map<string, EditorState>()
  private readonly edited = new Set<() => void>()
  private view: EditorView | null = null
  private shown: string | null = null

  constructor(surface: SurfaceArea) {
    this.surface = surface
    this.asking = new Asking(surface)
    const held = given(surface.data)
    this.seen = new Store<Seen>({ ...held, active: null, saving: mayWrite(held) ? 'saved' : 'read', isLosing: false, canUndo: false, canRedo: false, turn: 0, isReady: false })
    this.room = new Room(surface, {
      onArrived: (arrived) => this.arrived(arrived),
      onState: () => this.tellSaving(),
      onPeople: (members) => {
        this.people.set(members)
        this.showPeople()
      },
      onSettled: () => surface.send('save'),
      onClosed: () => surface.send('again'),
    })
    surface.onData((data) => this.told(given(data)))
  }

  async start(): Promise<void> {
    const { id, main } = this.seen.get()
    await this.room.join(id)
    const first = this.at(main) ?? this.seen.get().entries.find(({ kind }) => kind === 'text')
    if (first && this.seen.get().active === null) this.open(first.id)
  }

  readonly onEdited = (listener: () => void): (() => void) => {
    this.edited.add(listener)
    return () => this.edited.delete(listener)
  }

  at(path: string): Entry | undefined {
    return this.seen.get().entries.find((entry) => entry.path === path)
  }

  entry(id: string | null): Entry | undefined {
    return this.seen.get().entries.find((entry) => entry.id === id)
  }

  text(id: string): Text | undefined {
    return this.room.text(id)
  }

  facts(): Facts[] {
    return this.seen.get().entries.flatMap(({ id, path, kind }) => {
      const doc = kind === 'text' ? this.text(id) : undefined
      return doc ? [factsOf(path, doc)] : []
    })
  }

  sources(): Source[] {
    return this.seen.get().entries.filter(isShownKind).flatMap(({ id, path, kind, blob }): Source[] => {
      if (kind === 'file') return blob ? [{ path, blob }] : []
      const doc = this.text(id)
      return doc ? [{ path, text: doc }] : []
    })
  }

  private told(now: Given): void {
    const before = this.seen.get()
    const gone = before.entries.filter(({ id }) => !now.entries.some((entry) => entry.id === id))
    for (const { id } of gone) {
      this.room.drop(id)
      this.states.delete(id)
    }
    const isGone = gone.some(({ id }) => id === before.active)
    this.seen.change({ ...now, ...(isGone ? { active: null } : {}) })
    if (isGone) this.open(this.at(now.main)?.id ?? null)
    this.bringMissing()
    this.talk.mark()
    this.changed()
  }

  private bringMissing(): void {
    for (const { id, kind } of this.seen.get().entries) if (kind === 'text' && this.seen.get().isReady && !this.room.has(id)) this.surface.send('text', id)
  }

  readonly bring = (id: string, words: string): void => {
    if (this.entry(id)) this.room.begin(id, words)
  }

  attach(view: EditorView | null): void {
    this.view = view
    this.shown = null
    this.show()
  }

  open(id: string | null): void {
    this.keep()
    this.seen.change({ active: id })
    this.show()
    this.tellPlace()
  }

  private keep(): void {
    if (this.view && this.shown !== null) this.states.set(this.shown, this.view.state)
  }

  private show(): void {
    const { active } = this.seen.get()
    if (!this.view || active === null || this.shown === active) return
    const state = this.stateOf(active)
    if (!state) return
    this.shown = active
    this.view.setState(state)
    this.tellDepth()
    this.showPeople()
    this.talk.mark()
  }

  private stateOf(id: string): EditorState | undefined {
    const doc = this.text(id)
    if (!doc) return undefined
    const { talk } = this
    const project = { facts: () => this.facts(), entries: () => this.seen.get().entries }
    const known = this.states.get(id)
    if (known) return known
    return EditorState.create({ doc, extensions: [setup(project, this.surface.theme.locale, this.room.mayWrite), others, marked(talk.choose), mayRemark(this.seen.get()) ? remarking(this.surface.theme.locale, talk.begin) : []] })
  }

  readonly heard = (transactions: readonly Transaction[]): void => {
    for (const transaction of transactions) {
      if (transaction.docChanged && !transaction.annotation(theirs) && this.shown !== null) this.room.edit(this.shown, transaction.changes)
    }
    if (transactions.some(({ docChanged }) => docChanged)) this.changed()
    if (transactions.some(({ selection, docChanged }) => selection || docChanged)) this.tellPlace()
    this.tellDepth()
  }

  private arrived(arrived: readonly Arrived[]): void {
    for (const { file, changes } of arrived) {
      if (!changes) continue
      const spec: TransactionSpec = { changes, annotations: [theirs.of(true), Transaction.addToHistory.of(false)] }
      if (this.shown === file) this.view?.dispatch(spec)
      else {
        const state = this.states.get(file)
        if (state) this.states.set(file, state.update(spec).state)
      }
    }
    if (!this.seen.get().isReady) this.seen.change({ isReady: true })
    this.bringMissing()
    this.show()
    this.tellSaving()
    if (arrived.length > 0) this.changed()
  }

  write(id: string, changes: ChangeSet): void {
    if (changes.empty) return
    if (this.shown === id) return void this.view?.dispatch({ changes, userEvent: 'input.replace' })
    const state = this.states.get(id)
    if (state) this.states.set(id, state.update({ changes }).state)
    this.room.edit(id, changes)
    this.changed()
  }

  put(id: string, from: number, to: number, insert: string): void {
    const doc = this.text(id)
    if (doc) this.write(id, ChangeSet.of({ from, to, insert: Text.of(insert.replaceAll('\r\n', '\n').split('\n')) }, doc.length))
  }

  overwrite(id: string, words: string): void {
    const doc = this.text(id)
    if (doc) this.write(id, difference(doc, Text.of(words.replaceAll('\r\n', '\n').split('\n'))))
  }

  go(path: string, line: number, near = ''): void {
    const entry = this.at(path)
    if (!entry) return
    this.open(entry.id)
    const { view } = this
    if (!view || this.shown !== entry.id) return
    const target = view.state.doc.line(Math.max(1, Math.min(line, view.state.doc.lines)))
    const at = near ? target.text.indexOf(near.trim()) : -1
    const head = target.from + (at < 0 ? 0 : at + near.trim().length)
    view.dispatch({ selection: { anchor: head }, effects: EditorView.scrollIntoView(head, { y: 'center' }) })
    view.focus()
  }

  point(id: string, head: number): void {
    this.open(id)
    const { view } = this
    if (!view || this.shown !== id) return
    const at = Math.min(head, view.state.doc.length)
    view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: 'center' }) })
  }

  private showPeople(): void {
    const there = othersIn(this.people.get()).filter(({ file, seat }) => file === this.shown && seat !== this.room.seat)
    this.view?.dispatch({ effects: setOthers.of(there) })
  }

  place(): { path: string; line: number } | null {
    const entry = this.entry(this.shown)
    if (!entry || !this.view) return null
    const { state } = this.view
    return { path: entry.path, line: state.doc.lineAt(state.selection.main.head).number }
  }

  readonly focus = (): void => this.view?.focus()

  get editor(): EditorView | null {
    return this.view
  }

  private tellPlace(): void {
    if (!this.view || this.shown === null) return
    const { from, to } = this.view.state.selection.main
    this.room.presence({ file: this.shown, from, to })
  }

  private tellDepth(): void {
    if (this.view) this.seen.change({ canUndo: undoDepth(this.view.state) > 0, canRedo: redoDepth(this.view.state) > 0 })
  }

  private tellSaving(): void {
    const { isDone, isOffline, isLosing } = this.room.state
    const saving = !this.room.mayWrite && this.seen.get().isReady ? 'read' : isOffline ? 'offline' : isDone ? 'saved' : 'saving'
    this.seen.change({ saving, isLosing: isLosing && !isDone })
  }

  private changed(): void {
    this.seen.change({ turn: this.seen.get().turn + 1 })
    for (const listener of this.edited) listener()
  }
}
