import type { LiveMember, LiveRoom } from '@a-cloud/ui/surface'
import type { Json } from '@a-cloud/ui/protocol'

export type Other = { id: string; name: string; at: Json }
type Told = { me: string; w: number; ready: boolean; at: Json }
type Seat = { person: string; name: string; told: Told }

const EVERY_MS = 250

const READS = 0
const WRITES_HIDDEN = 1
const WRITES = 2

function read(state: string | null): Told | null {
  try {
    return state === null ? null : (JSON.parse(state) as Told)
  } catch {
    return null
  }
}

export class Roster {
  ready = false
  write = false
  private there: Seat[] = []
  private at: Json = null
  private last = ''
  private timer: ReturnType<typeof setTimeout> | null = null

  constructor(
    private room: () => LiveRoom | null,
    private hidden: () => boolean,
    readonly me: string,
  ) {}

  take(members: readonly LiveMember[]): void {
    this.there = members.flatMap(({ person, name, state }) => {
      const told = read(state)
      return told ? [{ person, name, told }] : []
    })
  }

  sees(): boolean {
    return this.there.some(({ told }) => told.me === this.me)
  }

  isAlone(): boolean {
    return this.sees() && this.there.length === 1
  }

  leads(): boolean {
    return this.write && this.ready && this.first(this.there.filter(({ told }) => told.ready)) === this.me
  }

  isLed(): boolean {
    return this.there.some(({ told }) => told.ready && told.w > READS)
  }

  begins(): boolean {
    return this.write && this.sees() && !this.isLed() && this.first(this.there) === this.me
  }

  others(): Other[] {
    const mine = this.there.find(({ told }) => told.me === this.me)?.person
    const nearest = new Map<string, Seat>()
    for (const seat of this.there) {
      const known = nearest.get(seat.person)
      if (seat.person !== mine && (!known || seat.told.w >= known.told.w)) nearest.set(seat.person, seat)
    }
    return [...nearest.values()].map(({ person, name, told }) => ({ id: person, name, at: told.at }))
  }

  stand(at: Json): void {
    this.at = at
    this.tell()
  }

  tell(): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      this.now()
    }, EVERY_MS)
  }

  now(): void {
    const w = this.write ? (this.hidden() ? WRITES_HIDDEN : WRITES) : READS
    const told: Told = { me: this.me, w, ready: this.ready, at: this.others().length > 0 ? this.at : null }
    const text = JSON.stringify(told)
    if (text === this.last) return
    this.last = text
    this.room()
      ?.presence(told)
      .catch(() => (this.last = ''))
  }

  again(): void {
    this.last = ''
    this.now()
  }

  private first(there: readonly { told: Told }[]): string | undefined {
    const writing = there.map(({ told }) => told).filter(({ w }) => w > READS)
    const most = Math.max(READS, ...writing.map(({ w }) => w))
    return writing
      .filter(({ w }) => w === most)
      .map(({ me }) => me)
      .sort()[0]
  }
}
