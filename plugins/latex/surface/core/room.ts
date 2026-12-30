import type { Json } from '@a-cloud/ui/protocol'
import type { LiveMember, LiveRoom, SurfaceArea } from '@a-cloud/ui/surface'
import type { ChangeSet, Text } from '@codemirror/state'
import { Deciding, type Decided, type Decision } from './deciding.ts'
import { named } from './named.ts'
import { paced } from './pace.ts'
import { bytesOf } from './pieces.ts'
import { isBusy, isFine, wasRefused } from './refusals.ts'
import { settlesIn } from './settling.ts'
import { Shared, type Arrived } from './shared.ts'

const PAUSE_MS = 400
const PIECE_MS = 520
const PLACE_MS = 600
const HOLD_MS = 150
const STILL_MS = 5000
const AGAIN_MS = 3000
const MOST_LAST = 55_000

type Place = { file: string; from: number; to: number } | null

type Told = {
  onArrived: (arrived: readonly Arrived[]) => void
  onState: () => void
  onPeople: (members: readonly LiveMember[]) => void
  onSignal?: (from: string, data: Json) => void
  onSettled: (hasWritten: boolean) => void
  onClosed: (reason: string) => void
}

export class Room {
  readonly seat = named()
  private readonly shared = new Shared()
  private readonly deciding = new Deciding(this.shared)
  private readonly surface: Pick<SurfaceArea, 'live'>
  private readonly told: Told
  private room: LiveRoom | null = null
  private timer: ReturnType<typeof setTimeout> | null = null
  private settling: ReturnType<typeof setTimeout> | null = null
  private since: number | null = null
  private isUnsettled = false
  private written = 0
  private claimed = 0
  isLong = false
  isRefused = false
  private touched = new Set<string>()
  private hasFailed = false
  private write = false
  private place: Place = null
  private isAsking = false
  private flight: { batch: string; after: number; operations: string[] } | null = null

  constructor(surface: Pick<SurfaceArea, 'live'>, told: Told) {
    this.surface = surface
    this.told = told
  }

  get mayWrite(): boolean {
    return this.write
  }

  get state(): { isDone: boolean; isOffline: boolean; isLosing: boolean } {
    const isDone = !this.deciding.isWaiting && !this.shared.isWaiting && !this.shared.hasMore && !this.isUnsettled
    const isStuck = this.hasFailed || this.isRefused || this.deciding.isWaiting
    return { isDone, isOffline: this.hasFailed, isLosing: (this.isAsking || this.shared.isWaiting || this.shared.hasMore || this.deciding.isWaiting) && (isStuck || !this.fits(this.shared.waiting())) }
  }

  private fits(more: readonly string[]): boolean {
    const sent = this.isAsking || this.shared.isWaiting ? (this.flight?.operations ?? []) : []
    return bytesOf(JSON.stringify([...sent, ...more, ...more])) <= MOST_LAST
  }

  async join(project: string): Promise<void> {
    this.room = await this.surface.live.join('project', project, {
      onSnapshot: ({ version, write, snapshot }) => {
        const isFirst = this.shared.version === 0 && this.shared.ids.length === 0
        this.write = write
        this.hasFailed = false
        if (snapshot || this.shared.ids.length === 0) this.told.onArrived(this.shared.start(snapshot?.version ?? version, snapshot?.data ?? null))
        if (isFirst) this.catchUp(snapshot !== null && snapshot.version < version)
        this.soon()
      },
      onOps: (operations) => {
        const arrived = operations.flatMap(({ seq, batch, data }) => {
          if (seq <= this.shared.version) return []
          const one = this.shared.receive({ batch, data })
          this.shared.version = seq
          return one ? [one] : []
        })
        this.deciding.heard(new Set(operations.map(({ batch }) => batch)))
        this.told.onArrived(arrived)
        this.holdNow()
        if (this.deciding.isWaiting) this.soon()
      },
      onPresence: (members) => this.told.onPeople(members),
      onSignal: (from, data) => this.told.onSignal?.(from, data),
      onRights: (write) => {
        this.write = write
        this.told.onState()
      },
      onClosed: (reason) => this.told.onClosed(reason),
    })
    this.soon()
  }

  text(file: string): Text | undefined {
    return this.shared.text(file)
  }

  get ids(): readonly string[] {
    return this.shared.ids
  }

  get leftOver(): readonly string[] {
    return this.shared.leftOver
  }

  has(file: string): boolean {
    return this.shared.has(file)
  }

  begin(file: string, words: string): void {
    this.shared.begin(file, words)
    this.soon()
  }

  drop(file: string): void {
    this.shared.drop(file)
    this.touched.delete(file)
  }

  edit(file: string, changes: ChangeSet): void {
    this.shared.edit(file, changes)
    this.touched.add(file)
    this.written += 1
    this.isUnsettled = true
    this.hold()
    this.soon()
    this.told.onState()
  }

  decided(id: string): boolean {
    return this.shared.decided(id)
  }

  async decide(decision: Decision): Promise<Decided> {
    const answer = this.deciding.add(decision)
    this.soon()
    const how = await answer
    if (how === 'done') {
      this.written += 1
      this.isUnsettled = true
      this.touched.add(decision.file)
      this.after()
    }
    return how
  }

  presence(place: Place): void {
    this.place = place
    this.tellPlace()
  }

  readonly signal = (data: Json): void => void this.room?.signal(data).catch(() => undefined)

  private readonly tellPlace = paced(() => void this.room?.presence({ ...this.place, seat: this.seat }).catch(() => undefined), PLACE_MS)

  private readonly hold = paced(() => this.holdNow(), HOLD_MS)

  private holdNow(): void {
    const more = this.shared.waiting()
    if (more.length > 0 && this.fits(more)) void this.room?.last(more).catch(() => undefined)
  }

  private soon(delay = PAUSE_MS): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      void this.go()
    }, delay)
  }

  private next(): { batch: string; after: number; operations: string[] } | null {
    if (this.flight && this.shared.isSending(this.flight.batch)) return this.flight
    if (!this.shared.hasMore) return null
    const batch = named()
    return { batch, after: this.shared.version, operations: this.shared.take(batch) }
  }

  private async go(): Promise<void> {
    if (!this.room || !this.write || this.isAsking) return
    this.flight = this.next()
    if (!this.flight) return this.settleOne()
    const { batch, after, operations } = this.flight
    this.isAsking = true
    try {
      const answer = this.room.send(operations, { after, batch })
      this.holdNow()
      this.told.onState()
      const { outcome, version } = await answer
      this.isRefused = false
      const own = outcome === 'stored' ? this.shared.stored(batch, version) : []
      if (own.length > 0) this.told.onArrived(own)
      if (outcome !== 'stored' && this.shared.isSending(batch)) this.shared.refused()
      if (outcome === 'full') await this.room.snapshot(this.shared.version, this.shared.snapshot())
      this.hasFailed = false
      this.after()
    } catch (cause) {
      this.isRefused = wasRefused(cause)
      if (this.isRefused) this.shared.tooMuch()
      this.hasFailed = !isBusy(cause) && !this.isRefused
      this.soon(AGAIN_MS)
    } finally {
      this.isAsking = false
      this.holdNow()
    }
    this.told.onState()
  }

  private async settleOne(): Promise<void> {
    const { room } = this
    if (!room || !this.deciding.isWaiting) return
    this.isAsking = true
    try {
      const how = await this.deciding.next((operations, options) => room.send(operations, options), named)
      if (how === 'full') await room.snapshot(this.shared.version, this.shared.snapshot())
      this.hasFailed = false
      if (this.deciding.isWaiting) this.soon()
    } catch (cause) {
      if (wasRefused(cause)) this.deciding.tooMuch()
      else this.hasFailed = !isBusy(cause)
      this.soon(AGAIN_MS)
    } finally {
      this.isAsking = false
    }
    this.told.onState()
  }

  private catchUp(isBehind: boolean): void {
    if (!this.write) return
    if (!isBehind) return this.told.onSettled(false)
    this.isUnsettled = true
    this.after()
  }

  private after(): void {
    const now = Date.now()
    this.since ??= now
    const size = this.shared.ids.reduce((sum, id) => sum + (this.shared.text(id)?.length ?? 0), 0)
    const wait = settlesIn(now - this.since, size)
    if (wait === 0) void this.settle()
    if (this.shared.hasMore || this.deciding.isWaiting) return this.soon(this.shared.hasMore ? PIECE_MS : PAUSE_MS)
    if (this.settling) clearTimeout(this.settling)
    if (wait > 0) this.settling = setTimeout(() => void this.settle(), wait)
  }

  private async settle(): Promise<void> {
    if (!this.room || !this.write || this.shared.isWaiting) return
    const { touched } = this
    this.touched = new Set(this.shared.unsent)
    this.since = null
    try {
      await this.room.snapshot(this.shared.version, this.shared.snapshot()).catch(isFine)
      this.isUnsettled = this.touched.size > 0
      this.claimed = this.written
      this.told.onSettled(this.claimed > 0)
    } catch (cause) {
      for (const file of touched) this.touched.add(file)
      this.hasFailed = !isBusy(cause)
      this.after()
    }
    this.told.onState()
  }

  saved(how: string): void {
    this.isLong = how === 'long'
    if (how === 'done') this.written -= this.claimed
    this.claimed = 0
    if (how === 'failed') {
      this.isUnsettled = true
      setTimeout(() => this.after(), AGAIN_MS)
    }
    this.told.onState()
  }

  async still(): Promise<void> {
    let { version } = this.shared
    let end = Date.now() + STILL_MS
    while ((this.shared.isWaiting || this.shared.hasMore) && Date.now() < end) {
      await new Promise((resolve) => setTimeout(resolve, 50))
      if (this.shared.version > version) end = Date.now() + STILL_MS
      version = this.shared.version
    }
    if (this.settling) clearTimeout(this.settling)
    await this.settle()
  }

  get unkept(): string[] {
    return [...this.touched]
  }
}
