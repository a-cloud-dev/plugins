import type { LiveHandlers, LiveMember, LiveOperation, LiveRoom } from '@a-cloud/ui/surface'
import { Board } from '../model/board.ts'
import type { Changes } from '../model/change.ts'
import { slim, thingOf } from '../model/check.ts'
import { PLAIN, type Plain, type Thing } from '../model/thing.ts'
import type { Shelf, Stored } from '../live/roles.ts'
import { Room } from '../live/room.ts'

const MOST_OPS = 10_000
const MOST_BYTES = 64 * 1024
type Seat = { id: string; person: string; write: boolean; state: string | null; handlers: LiveHandlers; isCut: boolean; seen: number }

const soon = (): Promise<void> => new Promise((done) => setTimeout(done, Math.random() * 4))

export class Hall {
  ops: LiveOperation[] = []
  head = 0
  asked = 0
  isShut = false
  greets = true
  late = 2
  most = MOST_OPS
  snapshot: { version: number; data: string } | null = null
  loses: (() => boolean) | null = null
  fails: (() => boolean) | null = null
  fault = 503
  refuses: ((op: string) => boolean) | null = null
  private seats: Seat[] = []
  private count = 0

  join(person: string, write: boolean): { join: (handlers: LiveHandlers) => Promise<LiveRoom>; seat: () => Seat } {
    this.count += 1
    const held: { seat: Seat | null } = { seat: null }
    const seat = (): Seat => {
      if (!held.seat) throw new Error('not joined')
      return held.seat
    }
    const join = async (handlers: LiveHandlers): Promise<LiveRoom> => {
      held.seat = { id: `m${this.count}`, person, write, state: null, handlers, isCut: this.isShut, seen: 0 }
      this.seats.push(held.seat)
      if (this.greets) setTimeout(() => this.greet(seat()), 0)
      return this.room(seat())
    }
    return { join, seat }
  }

  cut(seat: Seat): void {
    seat.isCut = true
    this.present()
  }

  back(seat: Seat): void {
    seat.isCut = false
    this.greet(seat)
  }

  close(seat: Seat, reason: 'revoked' | 'updated' | 'reverted'): void {
    this.seats = this.seats.filter((other) => other !== seat)
    seat.isCut = true
    if (reason === 'reverted') Object.assign(this, { ops: [], head: 0, snapshot: null })
    seat.handlers.onClosed?.(reason)
    this.present()
  }

  allow(seat: Seat, write: boolean): void {
    seat.write = write
    seat.handlers.onRights?.(write)
  }

  trim(): void {
    const from = this.snapshot?.version ?? 0
    this.ops = this.ops.filter(({ seq }) => seq > from)
  }

  private greet(seat: Seat): void {
    const isLate = this.snapshot !== null && (this.ops[0]?.seq ?? this.head + 1) > seat.seen + 1
    seat.handlers.onSnapshot?.({ version: this.head, write: seat.write, snapshot: isLate ? this.snapshot : null })
    const missed = this.ops.filter(({ seq }) => seq > (isLate ? (this.snapshot?.version ?? 0) : seat.seen))
    if (missed.length > 0) seat.handlers.onOps?.(missed)
    seat.seen = this.head
    this.present()
  }

  private present(): void {
    const there: LiveMember[] = this.seats.filter(({ isCut }) => !isCut).map(({ id, person, state }) => ({ member: id, person, name: person, state }))
    for (const seat of this.seats) if (!seat.isCut) seat.handlers.onPresence?.(there)
  }

  private room(seat: Seat): LiveRoom {
    const through = async (): Promise<void> => {
      await soon()
      if (seat.isCut) throw new Error('Network error')
    }
    return {
      send: async (texts, { after, batch = '' }) => {
        this.asked += 1
        await through()
        const answer = this.store(seat, texts, after, batch)
        await through()
        if (this.loses?.()) throw new Error('the answer was lost')
        return { ...answer, batch }
      },
      last: async () => undefined,
      presence: async (state) => {
        await through()
        seat.state = JSON.stringify(state)
        this.present()
      },
      signal: async (data) => {
        await through()
        for (const other of this.seats) if (!other.isCut) other.handlers.onSignal?.(seat.id, data)
      },
      snapshot: async (version, data) => {
        await through()
        if (version <= (this.snapshot?.version ?? 0) || version > this.head) throw new Error('refused')
        this.snapshot = { version, data }
        this.trim()
      },
      leave: async () => {
        this.seats = this.seats.filter((other) => other !== seat)
        this.present()
      },
    }
  }

  private store(seat: Seat, texts: readonly string[], after: number, batch: string): { outcome: 'stored' | 'behind' | 'full'; version: number } {
    const before = this.ops.findLast((op) => op.batch === batch)
    if (before) return { outcome: 'stored', version: before.seq }
    if (new TextEncoder().encode(texts.join('')).length > MOST_BYTES || texts.some((text) => this.refuses?.(text))) throw new Error('Request failed with status 422')
    if (this.fails?.()) throw new Error(`Request failed with status ${this.fault}`)
    if (!seat.write) throw new Error('Request failed with status 403')
    if (after !== this.head) return { outcome: 'behind', version: this.head }
    if (this.ops.length + texts.length > this.most) return { outcome: 'full', version: this.head }
    const added = texts.map((data, at) => ({ seq: this.head + at + 1, by: seat.person, batch, data }))
    this.head += added.length
    this.ops.push(...added)
    for (const other of this.seats) {
      if (other.isCut) continue
      other.seen = this.head
      setTimeout(() => other.handlers.onOps?.(added), this.late)
    }
    return { outcome: 'stored', version: this.head }
  }
}

export class Drive {
  version = 1
  saves = 0
  isAway = false
  onStoring: (() => void) | null = null
  onStored: (() => void) | null = null
  onFailing: (() => void) | null = null
  private text = '[]'
  private meta: Plain = {}

  constructor(things: readonly Thing[] = []) {
    this.text = JSON.stringify(things.map(slim))
  }

  get things(): Thing[] {
    const held: unknown = JSON.parse(this.text)
    return Array.isArray(held) ? held.flatMap((one) => thingOf(one) ?? []) : []
  }

  put(things: readonly Thing[], meta: Plain = {}): void {
    this.text = JSON.stringify(things.map(slim))
    this.meta = meta
    this.version += 1
  }

  readonly shelf: Shelf = {
    load: async () => {
      await soon()
      return { version: String(this.version), things: this.things, meta: this.meta }
    },
    store: async ({ things, meta }, version): Promise<Stored> => {
      const held = things.map((thing) => ({ ...thing }))
      await soon()
      if (this.isAway) {
        this.onFailing?.()
        await soon()
        return { outcome: 'failed', version: null }
      }
      if (version !== String(this.version)) return { outcome: 'conflict', version: null }
      this.onStoring?.()
      this.put(held, meta)
      this.saves += 1
      this.onStored?.()
      return { outcome: 'saved', version: String(this.version) }
    },
  }
}

export type Desk = { board: Board; room: Room; change: (changes: Changes) => void; cut: () => void; back: () => void; seat: () => Seat; signals: unknown[] }

export async function sit(hall: Hall, drive: Drive, person: string, write = true, longest = 80, onEnd: () => void = () => undefined): Promise<Desk> {
  const board = new Board()
  const signals: unknown[] = []
  const { join, seat } = hall.join(person, write)
  const times = { flush: 5, rest: 30, longest, known: 60, retry: 10 }
  const room = new Room({ join, shelf: drive.shelf, board, onSignal: (_, data) => signals.push(data), onEnd, times }, await drive.shelf.load())
  await room.start()
  const change = (changes: Changes): void => {
    board.change(changes)
    room.soon()
  }
  return { board, room, change, signals, seat, cut: () => hall.cut(seat()), back: () => hall.back(seat()) }
}

export async function until(fits: () => boolean, most = 8000): Promise<void> {
  const end = Date.now() + most
  while (!fits()) {
    if (Date.now() > end) throw new Error('it did not come')
    await new Promise((done) => setTimeout(done, 5))
  }
}

export const box = (id: string, part: Partial<Thing> = {}): Thing => ({ ...PLAIN, id, w: 100, h: 100, ...part })
export const text = (board: Board): string => JSON.stringify(board.all().map(slim))
export const isEven = (desks: readonly Desk[]): boolean => desks.every(({ board, room }) => room.isQuiet && room.store.get().state === 'open' && text(board) === text(desks[0]?.board ?? board))
