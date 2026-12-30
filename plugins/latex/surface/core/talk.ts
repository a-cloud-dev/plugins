import { ChangeSet } from '@codemirror/state'
import type { Asked } from '../editor/choosing.ts'
import { lookAt, setRemarks } from '../editor/marked.ts'
import type { Decided } from './deciding.ts'
import { mayWrite } from './given.ts'
import { Places } from './places.ts'
import { quoteOf, type Remark, type Span } from './remarks.ts'
import { textOf } from './shared.ts'
import { Store } from './store.ts'
import { mentionedIn } from './mentions.ts'
import type { Workspace } from './workspace.ts'

type Talking = { chosen: string | null; draft: Remark | null }

export const DRAFT = 'draft'

export class Talk {
  readonly span = new Store<Span | null>(null)
  readonly state = new Store<Talking>({ chosen: null, draft: null })
  private readonly work: Workspace
  private readonly places = new Places()
  private readonly taken = new Map<string, { file: string; from: number; was: string }>()
  private readonly told = new Set<string>()
  private readonly wanting = new Set<() => void>()

  constructor(work: Workspace) {
    this.work = work
  }

  readonly onWanted = (listener: () => void): (() => void) => {
    this.wanting.add(listener)
    return () => this.wanting.delete(listener)
  }

  private named(body: string): string[] {
    return mentionedIn(body, this.work.readers.found.get())
  }

  private async ask(wish: Record<string, string | number | string[] | null>): Promise<boolean> {
    return (await this.work.asking.ask('remark', wish)).done
  }

  readonly begin = (kind: Asked): void => {
    const { editor, seen } = this.work
    const { active, me } = seen.get()
    if (!editor || active === null) return
    const doc = this.work.text(active)
    const [from, to] = [this.work.based(editor.state.selection.main.from), this.work.based(editor.state.selection.main.to)]
    if (from === to || !doc) return
    const quote = quoteOf(doc, from, to)
    const put = kind === 'change' ? doc.sliceString(from, to) : ''
    this.places.forget(DRAFT)
    this.state.change({ chosen: DRAFT, draft: { id: DRAFT, entry: active, parent: null, kind, author: me, name: '', body: '', put, quote, from, to, state: 'open', at: '' } })
    this.mark()
    editor.dispatch({ selection: { anchor: editor.state.selection.main.to } })
    for (const listener of this.wanting) listener()
  }

  readonly drop = (): void => {
    this.state.change({ chosen: null, draft: null })
    this.mark()
    this.work.focus()
  }

  async finish(body: string, put: string): Promise<boolean> {
    const { draft } = this.state.get()
    const doc = draft && this.work.text(draft.entry)
    if (!draft || !doc) return false
    const place = this.places.of(draft, doc)
    if (!place) return false
    const made = { do: 'add', entry: draft.entry, body, people: this.named(body), from: place.from, to: place.to, quote: quoteOf(doc, place.from, place.to), put: draft.kind === 'change' ? put : null }
    const isDone = await this.ask(made)
    if (isDone) this.drop()
    return isDone
  }

  answer(to: Remark, body: string): Promise<boolean> {
    return this.ask({ do: 'add', parent: to.id, entry: to.entry, body, people: this.named(body), put: null })
  }

  rewrite({ id }: Remark, body: string): Promise<boolean> {
    return this.ask({ do: 'change', id, body, people: this.named(body) })
  }

  close({ id }: Remark, state: string): Promise<boolean> {
    return this.ask({ do: 'change', id, state })
  }

  remove({ id }: Remark): Promise<boolean> {
    return this.ask({ do: 'delete', id })
  }

  private decide({ id, entry }: Remark, isIn: boolean, find: () => ChangeSet | null): Promise<Decided> {
    return this.work.room.decide({ id, isIn, file: entry, find })
  }

  async accept(remark: Remark): Promise<Decided> {
    this.told.add(remark.id)
    const how = await this.decide(remark, true, () => {
      const doc = this.work.text(remark.entry)
      const place = this.current(remark)
      if (!doc || !place) return null
      this.taken.set(remark.id, { file: remark.entry, from: place.from, was: doc.sliceString(place.from, place.to) })
      return ChangeSet.of({ from: place.from, to: place.to, insert: textOf(remark.put) }, doc.length)
    })
    if (how === 'done') await this.close(remark, 'accepted')
    else this.told.delete(remark.id)
    return how
  }

  async undo(remark: Remark): Promise<Decided> {
    if (!this.work.room.decided(remark.id)) return (await this.close(remark, 'open')) ? 'done' : 'gone'
    const how = await this.decide(remark, false, () => {
      const doc = this.work.text(remark.entry)
      const { from = -1, was = '' } = this.taken.get(remark.id) ?? {}
      if (!doc || from < 0 || doc.sliceString(from, from + remark.put.length) !== remark.put) return null
      return ChangeSet.of({ from, to: from + remark.put.length, insert: textOf(was) }, doc.length)
    })
    if (how !== 'done') return how
    const { from = 0, was = '' } = this.taken.get(remark.id) ?? {}
    this.places.put(remark, { from, to: from + was.length })
    this.told.delete(remark.id)
    await this.close(remark, 'open')
    return how
  }

  async all(remarks: readonly Remark[], how: 'accepted' | 'refused'): Promise<{ done: Remark[]; left: number }> {
    const done: Remark[] = []
    for (const remark of remarks) if (how === 'refused' ? await this.close(remark, how) : (await this.accept(remark)) === 'done') done.push(remark)
    return { done, left: remarks.length - done.length }
  }

  async back(remarks: readonly Remark[]): Promise<number> {
    let left = 0
    for (const remark of remarks.toReversed()) if ((await this.undo(remark)) !== 'done') left += 1
    return left
  }

  moved(file: string, changes: ChangeSet): void {
    this.places.moved(file, changes)
    for (const one of this.taken.values()) if (one.file === file && one.from <= changes.length) one.from = changes.mapPos(one.from, -1)
  }

  isOpen = ({ id, kind, state }: Remark): boolean => state === 'open' && !(kind === 'change' && this.work.room.decided(id))

  private agree(): void {
    const { remarks, role } = this.work.seen.get()
    if (!mayWrite({ role })) return
    for (const remark of remarks) {
      if (remark.state !== 'open' || this.isOpen(remark) || this.told.has(remark.id)) continue
      this.told.add(remark.id)
      void this.close(remark, 'accepted')
    }
  }

  private placed(remark: Remark): Remark {
    const doc = this.work.text(remark.entry)
    return { ...remark, ...(doc && this.places.of(remark, doc)) }
  }

  current(remark: Remark): { from: number; to: number } | null {
    const doc = this.work.text(remark.entry)
    const place = doc && this.places.sure(remark, doc)
    return place ?? null
  }

  look(remark: Remark): void {
    this.state.change({ chosen: remark.id })
    const doc = this.work.text(remark.entry)
    const place = doc && this.places.of(remark, doc)
    if (place) this.work.point(remark.entry, place.from)
    this.mark()
  }

  spanned(): void {
    const { from = 0, to = 0 } = this.work.editor?.state.selection.main ?? {}
    if (from !== to) this.span.set({ from: this.work.based(from), to: this.work.based(to) })
    else if (this.span.get()) this.span.set(null)
  }

  readonly choose = (id: string): void => {
    this.state.change({ chosen: id })
    this.mark()
    for (const listener of this.wanting) listener()
  }

  mark(): void {
    this.agree()
    const { editor, seen } = this.work
    const { active, remarks } = seen.get()
    const { draft, chosen } = this.state.get()
    this.places.see(remarks, this.work.text)
    if (!editor || active === null) return
    const open = remarks.filter(({ entry, parent, state }) => entry === active && parent === null && state === 'open')
      .filter((one) => this.isOpen(one) && !this.work.proposing.has(one.id))
    editor.dispatch({ effects: [setRemarks.of((draft?.entry === active ? [...open, draft] : open).map((one) => this.placed(one))), lookAt.of(chosen)] })
  }
}
