import { after, joined, type Change, type Changes } from './change.ts'
import { byPlace } from './order.ts'
import type { Patch, Plain, Thing } from './thing.ts'

export type Told = { readonly ids: ReadonlySet<string> | null }
type Listener = (told: Told) => void
type Since = { readonly seq: number; readonly changes: Changes }

export class Board {
  private confirmed = new Map<string, Thing>()
  private shown = new Map<string, Thing>()
  private flying: Changes = new Map()
  private waiting = new Map<string, Change>()
  private since: Since[] = []
  private row: readonly Thing[] | null = null
  private fresh: Thing[] | null = null
  private listeners = new Set<Listener>()
  meta: Plain = {}

  get = (id: string): Thing | undefined => this.shown.get(id)

  get size(): number {
    return this.shown.size
  }

  get isBehind(): boolean {
    return this.since.length > 0
  }

  get hasWaiting(): boolean {
    return this.waiting.size > 0 || this.flying.size > 0
  }

  all(): readonly Thing[] {
    this.row ??= [...this.shown.values()].sort(byPlace)
    this.fresh = null
    return this.row
  }

  settled(): readonly Thing[] {
    return [...this.confirmed.values()].sort(byPlace)
  }

  subscribe(listener: Listener): () => void {
    this.listeners.add(listener)
    return () => void this.listeners.delete(listener)
  }

  begin(things: Iterable<Thing>, meta: Plain = this.meta): void {
    this.confirmed = new Map([...things].map((thing) => [thing.id, thing]))
    this.since = []
    this.meta = meta
    this.rebuild()
  }

  change(changes: Changes): void {
    for (const [id, change] of changes) this.waiting.set(id, joined(this.waiting.get(id), change))
    this.refresh(changes.keys())
  }

  arrive(seq: number, changes: Changes, isMine = false): void {
    for (const [id, change] of changes) {
      const thing = after(this.confirmed.get(id), change)
      if (thing) this.confirmed.set(id, thing)
      else this.confirmed.delete(id)
    }
    this.since.push({ seq, changes })
    if (isMine) this.flying = new Map()
    this.refresh(changes.keys())
  }

  tune(patch: Plain, seq: number): void {
    this.meta = { ...this.meta, ...patch }
    this.since.push({ seq, changes: new Map() })
    this.tell(new Set())
  }

  marked(upto: number): void {
    this.since = this.since.filter(({ seq }) => seq > upto)
  }

  unsaved(): Changes {
    const all = new Map<string, Change>()
    for (const { changes } of this.since) for (const [id, change] of changes) all.set(id, joined(all.get(id), change))
    return all
  }

  take(pick: (waiting: Changes) => Changes): void {
    this.flying = pick(this.waiting)
    for (const id of this.flying.keys()) this.waiting.delete(id)
  }

  drop(): void {
    const ids = [...this.flying.keys()]
    this.flying = new Map()
    this.refresh(ids)
  }

  get sent(): Changes {
    return this.flying
  }

  rest(): Changes {
    return this.waiting
  }

  give(): void {
    const ids = [...this.flying.keys(), ...this.waiting.keys()]
    this.flying = new Map()
    this.waiting = new Map()
    this.refresh(ids)
  }

  back(): void {
    for (const [id, change] of this.flying) {
      const later = this.waiting.get(id)
      this.waiting.set(id, later ? joined(change, later) : change)
    }
    this.flying = new Map()
  }

  private seen(id: string): Thing | undefined {
    return after(after(this.confirmed.get(id), this.flying.get(id)), this.waiting.get(id))
  }

  private refresh(ids: Iterable<string>): void {
    const touched = new Set(ids)
    for (const id of touched) this.renew(id)
    if (touched.size > 0) this.tell(touched)
  }

  private renew(id: string): void {
    const old = this.shown.get(id)
    const thing = this.seen(id)
    if (thing) this.shown.set(id, thing)
    else this.shown.delete(id)
    if (this.row && old && thing && old.z === thing.z) this.replaced(old, thing)
    else if (old !== thing) this.row = null
  }

  private replaced(old: Thing, thing: Thing): void {
    if (!this.row) return
    const row = this.fresh ?? [...this.row]
    this.fresh = row
    let low = 0
    let high = row.length - 1
    while (low < high) {
      const middle = (low + high) >> 1
      const there = row[middle]
      if (there && byPlace(there, old) < 0) low = middle + 1
      else high = middle
    }
    row[low] = thing
    this.row = row
  }

  private rebuild(): void {
    const ids = new Set([...this.confirmed.keys(), ...this.flying.keys(), ...this.waiting.keys()])
    this.shown = new Map()
    for (const id of ids) {
      const thing = this.seen(id)
      if (thing) this.shown.set(id, thing)
    }
    this.row = null
    this.tell(null)
  }

  private tell(ids: ReadonlySet<string> | null): void {
    for (const listener of this.listeners) listener({ ids })
  }
}

export const setting = (patches: Iterable<readonly [string, Patch]>): Map<string, Change> => new Map([...patches].map(([id, patch]) => [id, { kind: 'set', patch }]))
export const adding = (things: Iterable<Thing>): Map<string, Change> => new Map([...things].map((thing) => [thing.id, { kind: 'new', thing }]))
export const removing = (ids: Iterable<string>): Map<string, Change> => new Map([...ids].map((id) => [id, { kind: 'del' }]))
