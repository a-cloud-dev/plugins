import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { copiedAs, type Loss } from './keeping.ts'
import { Store } from './store.ts'

export type SaveState = 'saved' | 'changed' | 'saving' | 'conflict' | 'failed' | 'locked' | 'held'
type Kept = { state: SaveState; edited: boolean; losses: readonly Loss[] | null }

type Bytes = Uint8Array<ArrayBuffer>
type Work = { name: string; bytes: (name: string) => Promise<Bytes>; losses: () => Promise<readonly Loss[] | null> }

const REST_MS = 1500
const LONGEST_MS = 10_000
const AGAIN_MS = 15_000
const HOUR_MS = 3_600_000
const QUICK = 8
const SPACED_MS = 120_000

export const earliest = (kept: readonly number[], now: number): number => {
  const recent = kept.filter((at) => at > now - HOUR_MS)
  return recent.length < QUICK ? 0 : Math.max(0, (recent.at(-1) ?? 0) + SPACED_MS - now)
}

export class Saving {
  readonly store: Store<Kept>
  private changedAt = 0
  private kept: readonly number[] = []
  private timer: ReturnType<typeof setTimeout> | null = null
  private again = false
  private checked: Promise<void> | null = null
  private answer: ((outcome: string) => void) | null = null

  constructor(
    private surface: Pick<SurfaceArea, 'send' | 'upload' | 'onMessage'>,
    private work: Work,
    writable: boolean,
  ) {
    this.store = new Store({ state: writable ? 'saved' : 'locked', edited: false, losses: [] })
    surface.onMessage(({ type, data }) => {
      if (type === 'saved') this.answer?.(String(data))
    })
  }

  changed(): void {
    const { state } = this.store.get()
    this.store.set({ edited: true })
    if (state === 'locked' || state === 'conflict' || state === 'held') return
    if (state === 'saving') return void (this.again = true)
    if (state === 'saved') this.changedAt = Date.now()
    this.store.set({ state: 'changed' })
    const wait = Math.min(REST_MS, Math.max(0, this.changedAt + LONGEST_MS - Date.now()))
    this.plan(Math.max(wait, earliest(this.kept, Date.now())))
  }

  now(): Promise<void> {
    return this.store.get().state === 'changed' || this.store.get().state === 'failed' ? this.save() : Promise.resolve()
  }

  check(): Promise<void> {
    if (this.store.get().state === 'locked') return Promise.resolve()
    this.checked ??= this.work.losses().then((losses) => {
      if (!losses || losses.length > 0) this.store.set({ state: 'held', losses })
    })
    return this.checked
  }

  accept(): void {
    const { edited } = this.store.get()
    this.store.set({ state: 'saved', losses: [] })
    if (edited) this.changed()
  }

  async upload(name = this.work.name): Promise<string> {
    return this.surface.upload(name, new Blob([await this.work.bytes(name)]))
  }

  async copy(): Promise<void> {
    const extension = copiedAs(this.work.name)
    const name = extension ? `${this.stem()}.${extension}` : this.work.name
    this.surface.send('copy', { upload: await this.upload(name), extension })
  }

  async export(extension: string, bytes: () => Promise<Bytes>): Promise<void> {
    const name = `${this.stem()}.${extension}`
    this.surface.send('export', { upload: await this.surface.upload(name, new Blob([await bytes()])), extension })
  }

  private stem(): string {
    return this.work.name.replace(/\.[^.]*$/, '')
  }

  private plan(wait: number): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.save(), wait)
  }

  private async save(): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.again = false
    await this.check()
    if (this.store.get().state === 'held') return
    this.store.set({ state: 'saving' })
    this.kept = [...this.kept.slice(-QUICK), Date.now()]
    const outcome = await this.send()
    if (outcome === 'saved') {
      this.store.set({ state: 'saved' })
      if (this.again) this.changed()
      return
    }
    this.store.set({ state: outcome === 'conflict' ? 'conflict' : 'failed' })
    if (outcome !== 'conflict') this.plan(AGAIN_MS)
  }

  private async send(): Promise<string> {
    try {
      const upload = await this.upload()
      return await new Promise<string>((resolve) => {
        this.answer = resolve
        this.surface.send('save', { upload } satisfies Json)
      })
    } catch {
      return 'failed'
    }
  }
}
