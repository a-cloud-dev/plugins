import type { LiveMember, SurfaceArea } from '@a-cloud/ui/surface'
import { ChangeSet, EditorState, type Text, Transaction, type TransactionSpec } from '@codemirror/state'
import type { EditorView } from '@codemirror/view'
import { redoDepth, undoDepth } from '@codemirror/commands'
import { othersIn, setOthers } from '../editor/others.ts'
import { toLine, toPlace } from '../editor/going.ts'
import { basedAt, facingAt, proposed, setProposal } from '../editor/proposal.ts'
import type { Facts } from '../editor/scan.ts'
import { turned } from '../editor/setup.ts'
import { pastFront } from '../rich/shown.ts'
import type { Source } from '../tex/typesetter.ts'
import { given, mayWrite, type Entry, type Given } from './given.ts'
import { rebased, type Proposal } from './hunks.ts'
import { Drafts, placeOf, theirs, type Place } from './drafts.ts'
import { heardBeside } from './beside.ts'
import { Asking } from './asking.ts'
import { Readers } from './mentions.ts'
import { factsIn, sourcesIn } from './sources.ts'
import { savingOf, type Saving } from './saving.ts'
import { handOver, keepLast } from './late.ts'
import { LinkedTexts } from './linked.ts'
import { Rescue } from './renewing.ts'
import { Room } from './room.ts'
import { Proposing } from './proposing.ts'
import { type Arrived } from './shared.ts'
import { Store } from './store.ts'
import { Talk } from './talk.ts'

export type Seen = Given & { active: string | null; saving: Saving; isLosing: boolean; canUndo: boolean; canRedo: boolean; turn: number; isReady: boolean; isSuggesting: boolean; isRich: boolean }

export class Workspace {
  readonly surface: SurfaceArea
  readonly seen: Store<Seen>
  readonly people = new Store<readonly LiveMember[]>([])
  readonly room: Room
  readonly asking: Asking
  readonly readers: Readers
  readonly talk = new Talk(this)
  readonly proposing = new Proposing(this)
  private readonly drafts: Drafts
  private readonly states = new Map<string, EditorState>()
  private moved = (): void => undefined
  private readonly edited = new Set<() => void>()
  editor: EditorView | null = null
  private shown: string | null = null
  isClosed = false

  constructor(surface: SurfaceArea) {
    this.surface = surface
    this.asking = new Asking(surface)
    this.readers = new Readers(this.asking)
    const held = given(surface.data)
    this.seen = new Store<Seen>({ ...held, active: null, saving: mayWrite(held) ? 'saved' : 'read', isLosing: false, canUndo: false, canRedo: false, turn: 0, isReady: false, isSuggesting: held.role === 'comment', isRich: held.isRich })
    this.drafts = new Drafts(this)
    this.room = new Room(surface, {
      onArrived: (arrived) => this.arrived(arrived),
      onState: () => this.tellSaving(),
      onPeople: (members) => {
        this.people.set(members)
        this.showPeople()
      },
      onSignal: (from, data) => heardBeside(this, from, data),
      onSettled: (wrote) => surface.send('save', { wrote }),
      onClosed: () => {
        this.isClosed = true
        void handOver(this).finally(() => surface.send('again'))
      },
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

  readonly onMoved = (listener: () => void): void => void (this.moved = listener)

  at(path: string): Entry | undefined {
    return this.seen.get().entries.find((entry) => entry.path === path)
  }

  entry(id: string | null): Entry | undefined {
    return this.seen.get().entries.find((entry) => entry.id === id)
  }

  readonly text = (id: string): Text | undefined => this.room.text(id)

  readonly words = (entry: Entry): Text | undefined => this.text(entry.id) ?? this.linked.get(entry)

  readonly facts = (): Facts[] => factsIn(this.seen.get().entries, this.words)

  readonly sources = (): Source[] => sourcesIn(this.seen.get().entries, this.words)

  private told(now: Given): void {
    const before = this.seen.get()
    const gone = before.entries.filter(({ id }) => !now.entries.some((entry) => entry.id === id))
    for (const { id, path } of gone) {
      if (this.room.unkept.includes(id)) void keepLast(this, [[path, this.text(id)?.toString() ?? '']])
      this.room.drop(id)
      this.states.delete(id)
    }
    const isGone = gone.some(({ id }) => id === before.active)
    this.seen.change({ ...now, isRich: before.isRich, ...(isGone ? { active: null } : {}) })
    this.suggest(now.role === 'comment' || (before.isSuggesting && mayWrite(now)))
    for (const file of this.proposing.met()) this.follow(file, null)
    if (isGone) (this.editor?.contentDOM.blur(), this.open(this.at(now.main)?.id ?? null))
    this.bringMissing()
    this.talk.mark()
    this.changed()
  }

  private bringMissing(): void {
    this.linked.ahead(this.seen.get().entries)
    for (const { id, kind } of this.seen.get().entries) if (kind === 'text' && this.seen.get().isReady && !this.room.has(id)) this.surface.send('text', id)
  }

  private readonly rescue = new Rescue(this)
  private readonly linked = new LinkedTexts((blob) => this.surface.read(blob), () => this.changed())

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

  turnRich(isRich = !this.seen.get().isRich): void {
    if (this.seen.get().isRich === isRich) return
    this.keep()
    this.seen.change({ isRich })
    for (const [id, state] of this.states) this.put(id, state, { effects: turned(this.drafts.kin(id)), ...(isRich ? pastFront(state) : {}) })
    this.surface.send('rich', isRich)
  }

  proposals(): [string, Proposal][] {
    this.keep()
    return [...this.states].flatMap(([id, state]): [string, Proposal][] => {
      const held = proposed(state)
      return held ? [[id, held]] : []
    })
  }

  readonly based = (at: number): number => basedAt(this.editor?.state, at)
  attach(view: EditorView | null): void {
    this.editor = view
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
    if (this.editor && this.shown !== null) this.states.set(this.shown, this.editor.state)
  }

  private show(): void {
    const { active } = this.seen.get()
    if (!this.editor || active === null || this.shown === active) return
    const state = this.stateOf(active)
    if (!state) return
    this.shown = active
    this.editor.setState(state)
    this.tellPlace()
    this.tellDepth()
    this.showPeople()
    this.talk.mark()
  }

  private stateOf(id: string): EditorState | undefined {
    const doc = this.text(id)
    if (!doc) return undefined
    return this.states.get(id) ?? this.drafts.begun(id, doc)
  }

  readonly heard = (transactions: readonly Transaction[]): void => {
    for (const transaction of transactions) {
      if (transaction.docChanged && !transaction.annotation(theirs) && this.shown !== null) {
        if (proposed(transaction.startState)) this.proposing.soon()
        else (this.room.edit(this.shown, transaction.changes), this.talk.moved(this.shown, transaction.changes))
      }
    }
    if (transactions.some(({ docChanged }) => docChanged)) this.changed()
    if (transactions.some(({ selection, docChanged }) => selection || docChanged)) {
      this.tellPlace()
      this.moved()
    }
    this.tellDepth()
  }

  private follow(file: string, changes: ChangeSet | null): void {
    const state = this.shown === file ? this.editor?.state : this.states.get(file)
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
    if (this.shown === file) this.editor?.dispatch(spec)
    else this.states.set(file, state.update(spec).state)
  }

  private arrived(arrived: readonly Arrived[]): void {
    this.rescue.look()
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
    if (this.shown === id) return void this.editor?.dispatch({ changes, userEvent: 'input.replace' })
    const state = this.states.get(id)
    if (state) this.states.set(id, state.update({ changes }).state)
    this.room.edit(id, changes)
    this.changed()
  }

  go(path: string, line: number, near = ''): void {
    const entry = this.at(path)
    if (!entry) return
    this.open(entry.id)
    if (this.editor && this.shown === entry.id) toLine(this.editor, line, near)
  }

  point(id: string, head: number): void {
    this.open(id)
    if (this.editor && this.shown === id) toPlace(this.editor, facingAt(this.editor.state, head))
  }

  private showPeople(): void {
    const there = othersIn(this.people.get()).filter(({ file, seat }) => file === this.shown && seat !== this.room.seat).map((one) => ({ ...one, from: facingAt(this.editor?.state, one.from), to: facingAt(this.editor?.state, one.to) }))
    this.editor?.dispatch({ effects: setOthers.of(there) })
  }

  readonly place = (): Place | null => placeOf(this)

  readonly focus = (): void => void (document.activeElement?.closest('.rich-table') || this.editor?.focus())

  private tellPlace(): void {
    if (!this.editor || this.shown === null) return
    const { from, to } = this.editor.state.selection.main
    this.room.presence({ file: this.shown, from: this.based(from), to: this.based(to) })
  }

  private tellDepth(): void {
    if (this.editor) this.seen.change({ canUndo: undoDepth(this.editor.state) > 0, canRedo: redoDepth(this.editor.state) > 0 })
  }

  tellSaving(): void {
    this.seen.change(savingOf(this))
  }

  private changed(): void {
    this.seen.change({ turn: this.seen.get().turn + 1 })
    for (const listener of this.edited) listener()
  }
}
