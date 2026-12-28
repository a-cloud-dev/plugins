import type { LiveHandlers, LiveOperation, LiveRoom } from '@a-cloud/ui/surface'
import type { Bytes, Desk, Shelf } from './roles.ts'
import { Together } from './together.ts'

type Seat = { id: string; handlers: LiveHandlers; state: string | null; name: string; end: number }

export const coded = (words: readonly string[]) => new TextEncoder().encode(JSON.stringify(words)) as Bytes
type Locked = { lock: string; words: string[] }
const read = (bytes: Bytes) => JSON.parse(new TextDecoder().decode(bytes)) as string[] | Locked
export const lockOf = (bytes: Bytes): string | null => {
  const held = read(bytes)
  return Array.isArray(held) ? null : held.lock
}
export const decoded = (bytes: Bytes): string[] => {
  const held = read(bytes)
  return Array.isArray(held) ? held : held.words
}
const lockedAs = (lock: string | null, words: readonly string[]) => (lock === null ? coded(words) : (new TextEncoder().encode(JSON.stringify({ lock, words })) as Bytes))

export class Cloud {
  ops: LiveOperation[] = []
  end = 0
  kept: { version: number; data: string } | null = null
  file = { version: 'v0', bytes: coded(['start']) }
  saves = 0
  offline = new Set<string>()
  isFull = false
  snapshots = 0
  deaf = 0
  takes = 12
  slow = new Set<string>()
  held = new Map<string, readonly string[]>()
  onSend = () => undefined as void
  private seats: Seat[] = []
  private next = 0

  put(words: readonly string[], lock: string | null = null): string {
    this.file = { version: `v${++this.next}`, bytes: lockedAs(lock, words) }
    return this.file.version
  }

  join(name: string, handlers: LiveHandlers): Promise<LiveRoom> {
    const seat: Seat = { id: `s${++this.next}`, handlers, state: null, name, end: 0 }
    if (this.deaf-- > 0) return Promise.resolve(this.silent())
    this.seats.push(seat)
    setTimeout(() => {
      handlers.onSnapshot?.({ version: this.end, write: true, snapshot: this.kept })
      seat.end = this.kept?.version ?? 0
      this.hear(seat)
      this.roll()
    }, 5)
    return Promise.resolve({
      last: async (more) => void this.held.set(name, more),
      send: async (texts, { after, batch = '' }) => {
        this.held.delete(name)
        this.onSend()
        await new Promise((go) => setTimeout(go, this.slow.has(name) ? 600 : 10))
        if (this.offline.has(name)) throw new Error('offline')
        if (!this.seats.includes(seat)) throw new Error('gone')
        const known = this.ops.findLast((op) => op.batch === batch)
        if (known) return { outcome: 'stored', version: known.seq, batch }
        if (after !== this.end) return { outcome: 'behind', version: this.end, batch }
        const added = texts.map((data) => ({ seq: ++this.end, by: name, batch, data }))
        this.ops.push(...added)
        this.seats.forEach((other) => setTimeout(() => this.hear(other), 7))
        return { outcome: 'stored', version: this.end, batch }
      },
      presence: async (state) => {
        seat.state = JSON.stringify(state)
        this.roll()
      },
      signal: async (data) => this.seats.forEach((other) => other !== seat && setTimeout(() => other.handlers.onSignal?.(seat.id, data), 5)),
      snapshot: async (version, data) => {
        if (this.offline.has(name) || this.isFull) throw new Error('offline')
        if (version <= (this.kept?.version ?? 0) || version > this.end) return
        this.snapshots += 1
        this.ops = this.ops.filter(({ seq }) => seq > (this.kept?.version ?? 0))
        this.kept = { version, data }
      },
      leave: async () => {
        this.seats = this.seats.filter((other) => other !== seat)
        this.roll()
      },
    })
  }

  vanish(name: string): void {
    this.seats.filter((seat) => seat.name === name).forEach((seat) => (seat.state = null))
    this.roll()
  }

  nextDay(): void {
    this.ops = this.ops.filter(({ seq }) => seq > (this.kept?.version ?? 0))
  }

  back(name: string): void {
    this.offline.delete(name)
    this.seats
      .filter((seat) => seat.name === name)
      .forEach((seat) => {
        if (this.kept && seat.end < this.kept.version) {
          seat.handlers.onSnapshot?.({ version: this.end, write: true, snapshot: this.kept })
          seat.end = this.kept.version
        }
        this.hear(seat)
      })
  }

  private hear(seat: Seat): void {
    if (this.offline.has(seat.name) || !this.seats.includes(seat)) return
    const missed = this.ops.filter(({ seq }) => seq > seat.end)
    if (missed.length === 0) return
    seat.end = this.end
    seat.handlers.onOps?.(missed)
  }

  update(): void {
    const old = this.seats
    this.seats = []
    old.forEach(({ handlers }) => handlers.onClosed?.('updated'))
  }

  private silent(): LiveRoom {
    const never = () => new Promise<never>(() => undefined)
    return { send: never, last: never, presence: never, signal: never, snapshot: never, leave: never }
  }

  private roll(): void {
    const members = this.seats.map(({ id, name, state }) => ({ member: id, person: name, name, state }))
    this.seats.forEach(({ handlers }) => setTimeout(() => handlers.onPresence?.(members), 3))
  }
}

type Step = { more: string[]; less: string[] }

export class Person {
  words: string[] = []
  clashes = 0
  renewed = 0
  shut = 0
  works = 0
  shutOut = 0
  lock: string | null = null
  fails = new Set<string>()
  isCut = false
  live: Together
  private agreed: string[]
  private sent: string[] | null = null
  private filed: string[]

  constructor(
    readonly cloud: Cloud,
    readonly name: string,
  ) {
    const { version, bytes } = cloud.file
    this.words = this.agreed = this.filed = decoded(bytes)
    let count = 0
    const told = { onWork: () => void (this.works += 1), onClash: () => void (this.clashes += 1), onStale: () => undefined, onCut: (isCut: boolean) => void (this.isCut = isCut), onShut: () => void (this.shut += 1), onLocked: () => void (this.shutOut += 1) }
    this.live = new Together(this.desk(), this.shelf(), told, version, () => `${name}${++count}`, () => false)
  }

  come(): this {
    void this.live.start((handlers) => this.cloud.join(this.name, handlers))
    return this
  }

  write(...words: string[]): void {
    this.words = [...this.words, ...words]
    this.live.changed()
  }

  protect(lock: string | null): Promise<string> {
    const { lock: before } = this
    const turn = (name: string, to: string | null) => async () => {
      if (!this.fails.has('back') || name !== 'back') this.lock = to
      this.breaks(name)
    }
    return this.live.relock(turn('set', lock), turn('back', before))
  }

  private breaks(step: string): void {
    if (this.fails.has(step)) throw new Error(`${step} broke`)
  }

  quietly(word: string): void {
    this.words = [...this.words, word]
  }

  unwrite(word: string): void {
    this.words = this.words.filter((one) => one !== word)
    this.live.changed()
  }

  private diff(old: readonly string[], now: readonly string[]): Step | null {
    const step = { more: now.filter((word) => !old.includes(word)), less: old.filter((word) => !now.includes(word)) }
    return step.more.length + step.less.length > 0 ? step : null
  }

  private apply(old: readonly string[], step: Step | null): string[] {
    return step ? [...old.filter((word) => !step.less.includes(word)), ...step.more.filter((word) => !old.includes(word))].sort() : [...old]
  }

  private desk(): Desk {
    const run: Desk['run'] = async (id, params = {}) => {
      if (id === 'room.mine') {
        const step = this.diff(this.agreed, this.words)
        this.sent = step ? this.words : null
        return step && { step, mark: String(this.apply(this.agreed, step)) }
      }
      if (id === 'room.ahead') {
        const base = this.sent ?? this.agreed
        const step = this.diff(base, this.words)
        return step && { step, mark: String(this.apply(base, step)) }
      }
      if (id === 'room.stored') this.filed = this.agreed
      if (id !== 'room.take') return null
      if (params['own']) return void (this.agreed = [...(this.sent ?? this.agreed)].sort())
      await new Promise((go) => setTimeout(go, this.cloud.takes))
      const step = params['step'] as Step
      const after = this.apply(this.agreed, step)
      if (String(after) !== params['mark']) throw new Error('apart')
      this.words = this.apply(after, this.diff(this.agreed, this.words))
      this.agreed = after
      return null
    }
    const renew: Desk['renew'] = async (bytes, alone) => {
      this.breaks('renew')
      if (lockOf(bytes) !== null && lockOf(bytes) !== this.lock) throw new Error('the password is incorrect')
      this.lock = lockOf(bytes)
      this.renewed += 1
      const words = decoded(bytes)
      this.words = this.apply(words, this.diff(alone ? this.filed : this.agreed, this.words))
      this.agreed = this.filed = words
    }
    return { run, renew, agreed: async (sent) => (this.breaks('agreed'), lockedAs(this.lock, sent && this.sent ? this.sent : this.agreed)) }
  }

  private shelf(): Shelf {
    return {
      store: async (bytes, version) => {
        await new Promise((go) => setTimeout(go, 40))
        if (version !== this.cloud.file.version) return { outcome: 'conflict', version: null }
        this.cloud.saves += 1
        return { outcome: 'saved', version: this.cloud.put(decoded(bytes), lockOf(bytes)) }
      },
      now: async () => this.cloud.file.version,
      fresh: async () => ({ ...this.cloud.file }),
      known: () => undefined,
    }
  }
}
