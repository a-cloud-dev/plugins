import type { LiveMember, SurfaceArea } from '@a-cloud/ui/surface'
import { Annotation, ChangeSet, EditorState, Text, Transaction, type TransactionSpec } from '@codemirror/state'
import type { EditorView } from '@codemirror/view'
import { redoDepth, undoDepth } from '@codemirror/commands'
import { remarking } from '../editor/choosing.ts'
import { marked } from '../editor/marked.ts'
import { others, othersIn, setOthers } from '../editor/others.ts'
import { toLine, toPlace } from '../editor/going.ts'
import { basedAt, facingAt, proposed, proposing, setProposal } from '../editor/proposal.ts'
import type { Facts } from '../editor/scan.ts'
import { setup } from '../editor/setup.ts'
import type { Source } from '../tex/typesetter.ts'
import { given, mayRemark, mayWrite, type Entry, type Given } from './given.ts'
import { rebased, type Proposal } from './hunks.ts'
import { Asking } from './asking.ts'
import { factsIn, sourcesIn } from './sources.ts'
import { Room } from './room.ts'
import { Proposing } from './proposing.ts'
import { difference, type Arrived } from './shared.ts'
import { Store } from './store.ts'
import { Talk } from './talk.ts'

export type Saving = 'saved' | 'saving' | 'offline' | 'read'
export type Seen = Given & { active: string | null; saving: Saving; isLosing: boolean; canUndo: boolean; canRedo: boolean; turn: number; isReady: boolean; isSuggesting: boolean }

const theirs = Annotation.define<boolean>()

export class Workspace {
  readonly surface: SurfaceArea
  readonly seen: Store<Seen>
  readonly people = new Store<readonly LiveMember[]>([])
  readonly room: Room
  readonly asking: Asking
  readonly talk = new Talk(this)
  readonly proposing = new Proposing(this)
  private readonly states = new Map<string, EditorState>()
  private readonly edited = new Set<() => void>()
  private view: EditorView | null = null
  private shown: string | null = null

  constructor(surface: SurfaceArea) {
    this.surface = surface
    this.asking = new Asking(surface)
    const held = given(surface.data)
    this.seen = new Store<Seen>({ ...held, active: null, saving: mayWrite(held) ? 'saved' : 'read', isLosing: false, canUndo: false, canRedo: false, turn: 0, isReady: false, isSuggesting: held.role === 'comment' })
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
    return factsIn(this.seen.get().entries, (id) => this.text(id))
  }

  sources(): Source[] {
    return sourcesIn(this.seen.get().entries, (id) => this.text(id))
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
    this.suggest(now.role === 'comment' || (before.isSuggesting && mayWrite(now)))
    for (const file of this.proposing.met()) this.follow(file, null)
    if (isGone) this.open(this.at(now.main)?.id ?? null)
    this.bringMissing()
    this.talk.mark()
    this.changed()
  }

  private bringMissing(): void {
    for (const { id, kind } of this.seen.get().entries) if (kind === 'text' && this.seen.get().isReady && !this.room.has(id)) this.surface.send('text', id)
  }

  readonly bring = (id: string, words: string): void => void (this.entry(id) && this.room.begin(id, words))

  suggest(isOn: boolean): void {
    if (this.seen.get().isSuggesting === isOn) return
    this.states.clear()
    this.shown = null
    this.proposing.forget()
    this.seen.change({ isSuggesting: isOn })
    this.show()
    this.tellSaving()
  }

  readonly turnSuggesting = async (): Promise<void> => {
    const { isSuggesting } = this.seen.get()
    if (isSuggesting) await this.proposing.settle()
    if (mayWrite(this.seen.get())) this.suggest(!isSuggesting)
  }

  proposals(): [string, Proposal][] {
    this.keep()
    return [...this.states].flatMap(([id, state]): [string, Proposal][] => {
      const held = proposed(state)
      return held ? [[id, held]] : []
    })
  }

  readonly based = (at: number): number => basedAt(this.view?.state, at)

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
    const { isSuggesting } = this.seen.get()
    const held = isSuggesting ? this.proposing.begin(id, doc) : null
    return EditorState.create({ doc: held?.total.apply(held.base) ?? doc, extensions: [setup(project, this.surface.theme.locale, this.room.mayWrite || isSuggesting), proposing(held), others, marked(talk.choose), mayRemark(this.seen.get()) ? remarking(this.surface.theme.locale, talk.begin) : []] })
  }

  readonly heard = (transactions: readonly Transaction[]): void => {
    for (const transaction of transactions) {
      if (transaction.docChanged && !transaction.annotation(theirs) && this.shown !== null) {
        if (proposed(transaction.startState)) this.proposing.soon()
        else {
          this.room.edit(this.shown, transaction.changes)
          this.talk.moved(this.shown, transaction.changes)
        }
      }
    }
    if (transactions.some(({ docChanged }) => docChanged)) this.changed()
    if (transactions.some(({ selection, docChanged }) => selection || docChanged)) this.tellPlace()
    this.tellDepth()
  }

  private follow(file: string, changes: ChangeSet | null): void {
    const state = this.shown === file ? this.view?.state : this.states.get(file)
    if (!state) return
    const annotations = [theirs.of(true), Transaction.addToHistory.of(false)]
    const held = proposed(state)
    if (held) {
      const met = changes ?? ChangeSet.empty(held.base.length)
      const { proposal, view } = rebased(held, met, this.proposing.leaving(file, met))
      this.put(file, state, { changes: view, effects: setProposal.of(proposal), annotations })
    } else if (changes) this.put(file, state, { changes, annotations })
  }

  private put(file: string, state: EditorState, spec: TransactionSpec): void {
    if (this.shown === file) this.view?.dispatch(spec)
    else this.states.set(file, state.update(spec).state)
  }

  private arrived(arrived: readonly Arrived[]): void {
    for (const { file, changes } of arrived) {
      if (!changes) continue
      this.talk.moved(file, changes)
      this.follow(file, changes)
    }
    if (!this.seen.get().isReady) this.seen.change({ isReady: true })
    this.bringMissing()
    this.show()
    this.tellSaving()
    if (arrived.length > 0) {
      this.changed()
      this.talk.mark()
    }
  }

  write(id: string, changes: ChangeSet): void {
    if (changes.empty) return
    if (this.seen.get().isSuggesting) {
      this.room.edit(id, changes)
      return this.arrived([{ file: id, changes }])
    }
    if (this.shown === id) return void this.view?.dispatch({ changes, userEvent: 'input.replace' })
    const state = this.states.get(id)
    if (state) this.states.set(id, state.update({ changes }).state)
    this.room.edit(id, changes)
    this.changed()
  }

  overwrite(id: string, words: string): void {
    const doc = this.text(id)
    if (doc) this.write(id, difference(doc, Text.of(words.replaceAll('\r\n', '\n').split('\n'))))
  }

  go(path: string, line: number, near = ''): void {
    const entry = this.at(path)
    if (!entry) return
    this.open(entry.id)
    if (this.view && this.shown === entry.id) toLine(this.view, line, near)
  }

  point(id: string, head: number): void {
    this.open(id)
    if (this.view && this.shown === id) toPlace(this.view, facingAt(this.view.state, head))
  }

  private showPeople(): void {
    const there = othersIn(this.people.get()).filter(({ file, seat }) => file === this.shown && seat !== this.room.seat).map((one) => ({ ...one, from: facingAt(this.view?.state, one.from), to: facingAt(this.view?.state, one.to) }))
    this.view?.dispatch({ effects: setOthers.of(there) })
  }

  place(): { path: string; line: number } | null {
    const entry = this.entry(this.shown)
    if (!entry || !this.view) return null
    const { state } = this.view
    const doc = proposed(state)?.base ?? state.doc
    return { path: entry.path, line: doc.lineAt(this.based(state.selection.main.head)).number }
  }

  readonly focus = (): void => this.view?.focus()

  get editor(): EditorView | null {
    return this.view
  }

  private tellPlace(): void {
    if (!this.view || this.shown === null) return
    const { from, to } = this.view.state.selection.main
    this.room.presence({ file: this.shown, from: this.based(from), to: this.based(to) })
  }

  private tellDepth(): void {
    if (this.view) this.seen.change({ canUndo: undoDepth(this.view.state) > 0, canRedo: redoDepth(this.view.state) > 0 })
  }

  tellSaving(): void {
    const { isDone: isStill, isOffline, isLosing } = this.room.state
    const { isReady, isSuggesting } = this.seen.get()
    const isDone = (isStill || !this.room.mayWrite) && !this.proposing.isWaiting
    const saving = !this.room.mayWrite && isReady && !isSuggesting ? 'read' : isOffline ? 'offline' : isDone ? 'saved' : 'saving'
    this.seen.change({ saving, isLosing: isLosing && !isDone })
  }

  private changed(): void {
    this.seen.change({ turn: this.seen.get().turn + 1 })
    for (const listener of this.edited) listener()
  }
}
