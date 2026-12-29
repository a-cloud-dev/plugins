import type { LiveMember, LiveRoom, SurfaceArea } from '@a-cloud/ui/surface'
import type { ChangeSet, Text } from '@codemirror/state'
import { Shared, type Arrived } from './shared.ts'

const PAUSE_MS = 250
const AGAIN_MS = 3000
const SETTLE_MS = 1500
const SETTLE_MS_PER_CHAR = 1 / 800
const MOST_LAST = 50_000

export type RoomState = { isOpen: boolean; isWriting: boolean; isBehind: boolean }

type Told = {
  onArrived: (arrived: readonly Arrived[]) => void
  onState: () => void
  onPeople: (members: readonly LiveMember[]) => void
  onSettled: () => void
  onClosed: (reason: string) => void
}

const named = (): string => Array.from(crypto.getRandomValues(new Uint32Array(3)), (part) => part.toString(36)).join('')

export class Room {
  private readonly shared = new Shared()
  private readonly surface: SurfaceArea
  private readonly told: Told
  private room: LiveRoom | null = null
  private timer: ReturnType<typeof setTimeout> | null = null
  private settling: ReturnType<typeof setTimeout> | null = null
  private isUnsettled = false
  private hasFailed = false
  private write = false
  private isAsking = false
  private flight: { batch: string; after: number; operations: string[] } | null = null

  constructor(surface: SurfaceArea, told: Told) {
    this.surface = surface
    this.told = told
  }

  get mayWrite(): boolean {
    return this.write
  }

  get state(): { isDone: boolean; isOffline: boolean; isLosing: boolean } {
    const isDone = !this.shared.isWaiting && !this.shared.hasMore && !this.isUnsettled
    return { isDone, isOffline: this.hasFailed, isLosing: this.shared.waiting().join('').length > MOST_LAST }
  }

  async join(project: string): Promise<void> {
    this.room = await this.surface.live.join('project', project, {
      onSnapshot: ({ version, write, snapshot }) => {
        this.write = write
        this.hasFailed = false
        if (snapshot || this.shared.ids.length === 0) this.told.onArrived(this.shared.start(snapshot?.version ?? version, snapshot?.data ?? null))
        this.soon()
      },
      onOps: (operations) => {
        const arrived = operations.flatMap(({ seq, batch, data }) => {
          if (seq <= this.shared.version) return []
          const one = this.shared.receive({ batch, data })
          this.shared.version = seq
          return one ? [one] : []
        })
        this.told.onArrived(arrived)
      },
      onPresence: (members) => this.told.onPeople(members),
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

  has(file: string): boolean {
    return this.shared.has(file)
  }

  begin(file: string, words: string): void {
    this.shared.begin(file, words)
    this.soon()
  }

  drop(file: string): void {
    this.shared.drop(file)
  }

  edit(file: string, changes: ChangeSet): void {
    this.shared.edit(file, changes)
    this.isUnsettled = true
    this.hold()
    this.soon()
    this.told.onState()
  }

  presence(place: { file: string; from: number; to: number } | null): void {
    void this.room?.presence(place).catch(() => undefined)
  }

  private hold(): void {
    const more = this.shared.waiting()
    if (more.join('').length <= MOST_LAST) void this.room?.last(more).catch(() => undefined)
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
    if (!this.flight) return
    const { batch, after, operations } = this.flight
    this.isAsking = true
    try {
      const { outcome, version } = await this.room.send(operations, { after, batch })
      if (outcome === 'stored') this.shared.stored(batch, version)
      else if (this.shared.isSending(batch)) this.shared.refused()
      if (outcome === 'full') await this.room.snapshot(this.shared.version, this.shared.snapshot())
      this.hasFailed = false
      this.after()
    } catch {
      this.hasFailed = true
      this.soon(AGAIN_MS)
    } finally {
      this.isAsking = false
    }
    this.told.onState()
  }

  private after(): void {
    if (this.shared.hasMore) return this.soon()
    if (this.settling) clearTimeout(this.settling)
    const size = this.shared.ids.reduce((sum, id) => sum + (this.shared.text(id)?.length ?? 0), 0)
    this.settling = setTimeout(() => void this.settle(), SETTLE_MS + size * SETTLE_MS_PER_CHAR)
  }

  private async settle(): Promise<void> {
    if (!this.room || this.shared.isWaiting || this.shared.hasMore) return
    try {
      await this.room.snapshot(this.shared.version, this.shared.snapshot())
      this.isUnsettled = false
      this.told.onSettled()
    } catch {
      this.hasFailed = true
    }
    this.told.onState()
  }
}
