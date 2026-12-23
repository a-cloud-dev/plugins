import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { Pace } from './pace.ts'
import { Store } from './store.ts'

export type SaveState = 'saved' | 'changed' | 'waiting' | 'saving' | 'conflict' | 'failed' | 'locked'

type Work = { name: string; settled: () => Promise<unknown>; bytes: () => Promise<Uint8Array<ArrayBuffer>>; kept: () => void }

const REST_MS = 1500
const LONGEST_MS = 10_000
const AGAIN_MS = 15_000
type Told = (cause: unknown) => void

export const MOST_FILES = 30

export class Saving {
  readonly store: Store<{ state: SaveState }>
  private changedAt = 0
  private pace = new Pace()
  private timer: ReturnType<typeof setTimeout> | null = null
  private again = false
  private running: Promise<void> | null = null
  private answer: ((outcome: string) => void) | null = null

  constructor(
    private surface: Pick<SurfaceArea, 'send' | 'upload' | 'onMessage'>,
    private work: Work,
    writable: boolean,
  ) {
    this.store = new Store({ state: writable ? 'saved' : 'locked' })
    surface.onMessage(({ type, data }) => {
      if (type === 'saved') this.answer?.(String(data))
    })
  }

  changed(): void {
    const { state } = this.store.get()
    if (state === 'locked' || state === 'conflict') return
    if (state === 'saving') return void (this.again = true)
    if (state === 'saved') this.changedAt = Date.now()
    const slow = this.pace.wait(Date.now())
    this.store.set({ state: slow > LONGEST_MS ? 'waiting' : 'changed' })
    this.plan(Math.max(slow, Math.min(REST_MS, Math.max(0, this.changedAt + LONGEST_MS - Date.now()))))
  }

  async now(): Promise<boolean> {
    await this.work.settled()
    if (this.running) await this.running
    if (['changed', 'waiting', 'failed'].includes(this.store.get().state)) await this.save()
    return ['saved', 'locked'].includes(this.store.get().state)
  }

  async upload(): Promise<string> {
    const bytes = await this.work.bytes()
    return this.sent(this.work.name, bytes)
  }

  async copy(failed: Told): Promise<void> {
    try {
      this.surface.send('copy', { uploads: [await this.upload()] })
    } catch (cause) {
      failed(cause)
    }
  }

  async export(files: readonly { name: string; bytes: Uint8Array<ArrayBuffer> }[], failed: Told): Promise<void> {
    try {
      if (files.length > MOST_FILES) throw new Error('too_many')
      const uploads: string[] = []
      for (const { name, bytes } of files) uploads.push(await this.sent(name, bytes))
      this.surface.send('export', { uploads, names: files.map(({ name }) => name) })
    } catch (cause) {
      failed(cause)
    }
  }

  private async sent(name: string, bytes: Uint8Array<ArrayBuffer>): Promise<string> {
    const id = await this.surface.upload(name, new Blob([bytes]))
    this.pace.add(bytes.length, Date.now())
    return id
  }

  private plan(wait: number): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.save(), wait)
  }

  private save(): Promise<void> {
    this.running ??= this.run().finally(() => (this.running = null))
    return this.running
  }

  private async run(): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.again = false
    this.store.set({ state: 'saving' })
    const outcome = await this.send()
    if (outcome === 'saved') {
      this.work.kept()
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
        this.surface.send('save', { uploads: [upload] } satisfies Json)
      })
    } catch {
      return 'failed'
    }
  }
}
