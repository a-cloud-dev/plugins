import type { Text } from '@codemirror/state'
import type { Asked } from '../editor/choosing.ts'
import { lookAt, markedAt, setRemarks } from '../editor/marked.ts'
import { placeOf, quoteOf, type Remark } from './remarks.ts'
import { Store } from './store.ts'
import type { Workspace } from './workspace.ts'

export type Answer = 'done' | 'gone' | 'refused'
type Talking = { chosen: string | null; draft: Remark | null }

export const DRAFT = 'draft'

export class Talk {
  readonly state = new Store<Talking>({ chosen: null, draft: null })
  private readonly work: Workspace
  private readonly waiting = new Map<string, (isDone: boolean) => void>()
  private readonly wanting = new Set<() => void>()

  constructor(work: Workspace) {
    this.work = work
  }

  readonly onWanted = (listener: () => void): (() => void) => {
    this.wanting.add(listener)
    return () => this.wanting.delete(listener)
  }

  answered(key: string, isDone: boolean): void {
    this.waiting.get(key)?.(isDone)
    this.waiting.delete(key)
  }

  private ask(wish: Record<string, string | number | null>): Promise<boolean> {
    const key = crypto.randomUUID()
    return new Promise((resolve) => {
      this.waiting.set(key, resolve)
      this.work.surface.send('remark', { ...wish, key })
    })
  }

  readonly begin = (kind: Asked): void => {
    const { editor, seen } = this.work
    const { active, me } = seen.get()
    if (!editor || active === null) return
    const { from, to } = editor.state.selection.main
    if (from === to) return
    const quote = quoteOf(editor.state.doc, from, to)
    const put = kind === 'change' ? editor.state.sliceDoc(from, to) : ''
    this.state.change({ chosen: DRAFT, draft: { id: DRAFT, entry: active, parent: null, kind, author: me, name: '', body: '', put, quote, from, to, state: 'open', at: '' } })
    this.mark()
    editor.dispatch({ selection: { anchor: to } })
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
    const place = this.placeOf(draft, doc)
    if (!place) return false
    const made = { do: 'add', entry: draft.entry, body, from: place.from, to: place.to, quote: quoteOf(doc, place.from, place.to), put: draft.kind === 'change' ? put : null }
    const isDone = await this.ask(made)
    if (isDone) this.drop()
    return isDone
  }

  answer(to: Remark, body: string): Promise<boolean> {
    return this.ask({ do: 'add', parent: to.id, entry: to.entry, body, put: null })
  }

  rewrite({ id }: Remark, body: string): Promise<boolean> {
    return this.ask({ do: 'change', id, body })
  }

  close({ id }: Remark, state: string): Promise<boolean> {
    return this.ask({ do: 'change', id, state })
  }

  remove({ id }: Remark): Promise<boolean> {
    return this.ask({ do: 'delete', id })
  }

  async accept(remark: Remark): Promise<Answer> {
    if (!this.current(remark)) return 'gone'
    if (!(await this.close(remark, 'accepted'))) return 'refused'
    const place = this.current(remark)
    if (place) this.work.put(remark.entry, place.from, place.to, remark.put)
    return place ? 'done' : 'gone'
  }

  private placeOf(remark: Remark, doc: Text): { from: number; to: number } | null {
    const { editor, seen } = this.work
    if (editor && seen.get().active === remark.entry) {
      const mark = markedAt(editor.state, remark.id)
      if (mark) return mark
    }
    return placeOf(doc, remark)
  }

  current(remark: Remark): { from: number; to: number } | null {
    const doc = this.work.text(remark.entry)
    const place = doc && this.placeOf(remark, doc)
    return doc && place && quoteOf(doc, place.from, place.to) === remark.quote ? place : null
  }

  look(remark: Remark): void {
    this.state.change({ chosen: remark.id })
    const doc = this.work.text(remark.entry)
    const place = doc && this.placeOf(remark, doc)
    if (place) this.work.point(remark.entry, place.from)
    this.mark()
  }

  readonly choose = (id: string): void => {
    this.state.change({ chosen: id })
    this.mark()
    for (const listener of this.wanting) listener()
  }

  mark(): void {
    const { editor, seen } = this.work
    const { active, remarks } = seen.get()
    const { draft, chosen } = this.state.get()
    if (!editor || active === null) return
    const open = remarks.filter(({ entry, parent, state }) => entry === active && parent === null && state === 'open')
    editor.dispatch({ effects: [setRemarks.of(draft?.entry === active ? [...open, draft] : open), lookAt.of(chosen)] })
  }
}
