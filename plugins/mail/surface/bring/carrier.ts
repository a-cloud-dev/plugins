import { endOf, LARGEST } from './cut.ts'
import type { Held, Sent } from './types.ts'

type Now = { file: File; id: number | null; start: number; end: number; asked: boolean; seen: boolean }
export type Doors = { upload: (name: string, blob: Blob) => Promise<string>; send: (piece: Sent) => void; active: (id: number | null) => void; fail: (why: 'large' | 'failed') => void }

export const plainName = (name: string): string => name.replace(/\s+/g, ' ').trim().slice(0, 200)

export class Carrier {
  private queue: File[] = []
  private now: Now | null = null
  private held: Held[] = []

  constructor(private readonly doors: Doors) {}

  add(files: File[]): void {
    this.queue.push(...files)
    if (!this.now) void this.next()
  }

  private async next(): Promise<void> {
    const file = this.queue.shift()
    this.now = null
    if (!file) return this.doors.active(null)
    const begun = this.held.find((one) => one.state !== 'done' && one.size === file.size && one.name === plainName(file.name))
    this.now = { file, id: begun?.id ?? null, start: begun ? -1 : 0, end: 0, asked: false, seen: false }
    if (!begun) return this.piece(this.now)
    this.doors.active(begun.id)
    this.look()
  }

  private async piece(now: Now): Promise<void> {
    now.asked = true
    try {
      now.end = await endOf(now.file, now.start)
      if (now.end - now.start > LARGEST) throw new RangeError('large')
      const file = await this.doors.upload(now.file.name, now.file.slice(now.start, now.end))
      this.doors.send({ import: now.id, name: now.file.name, size: now.file.size, start: now.start, last: now.end >= now.file.size, file })
    } catch (error) {
      this.doors.fail(error instanceof RangeError ? 'large' : 'failed')
      await this.next()
    }
  }

  taken(id: number): void {
    if (!this.now) return
    this.now.id = id
    this.now.asked = false
    this.doors.active(id)
    this.look()
  }

  refused(): void {
    void this.next()
  }

  heard(imports: Held[]): void {
    this.held = imports
    this.look()
  }

  private look(): void {
    const now = this.now
    if (!now || now.asked || now.id === null) return
    const row = this.held.find((one) => one.id === now.id)
    if (row) now.seen = true
    if (row ? row.state === 'done' : now.seen) return void this.next()
    if (row?.state !== 'wanting' || row.before <= now.start) return
    now.start = row.before
    void this.piece(now)
  }
}
