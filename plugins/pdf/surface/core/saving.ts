import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { Store } from './store.ts'

export type SaveState = 'saved' | 'changed' | 'saving' | 'conflict' | 'refused' | 'failed' | 'locked'

export type Content = { bytes: Uint8Array<ArrayBuffer>; kept: number }
type Work = { name: string; settled: () => Promise<unknown>; content: (whole: boolean) => Promise<Content>; version: () => string; kept: (version: string) => void; newer: () => Promise<boolean> }
type Answer = { outcome: string; version: string | null }

const REST_MS = 500
const LONGEST_MS = 3000
const SHARE = 5
const LONGEST_PAUSE_MS = 30_000
const SHORTEST_PAUSE_MS = 2000
const BYTES_A_SECOND = 2_500_000
const AGAIN_MS = 15_000
const TRIES = 5
const OVER: readonly string[] = ['conflict', 'refused'] satisfies SaveState[]
const FAILED: Answer = { outcome: 'failed', version: null }
type Told = (cause: unknown) => void
type Made = { name: string; bytes: Uint8Array<ArrayBuffer> }

export const MOST_FILES = 30

export class Saving {
  readonly store: Store<{ state: SaveState }>
  readonly made = new Store<{ here: boolean; waiting: Made | null; given: string | null }>({ here: false, waiting: null, given: null })
  private changedAt = 0
  private freeAt = 0
  private size = 0
  private timer: ReturnType<typeof setTimeout> | null = null
  private again = false
  private running: Promise<void> | null = null
  private answer: ((answer: Answer) => void) | null = null

  constructor(
    private surface: Pick<SurfaceArea, 'send' | 'upload' | 'onMessage' | 'download'>,
    private work: Work,
    writable: boolean,
  ) {
    this.store = new Store({ state: writable ? 'saved' : 'locked' })
    surface.onMessage(({ type, data }) => {
      if (type === 'saved') this.answer?.(data as Answer)
    })
  }

  changed(): void {
    const { state } = this.store.get()
    if (state === 'locked' || OVER.includes(state)) return
    if (state === 'saving') return void (this.again = true)
    if (state === 'saved') this.changedAt = Date.now()
    this.store.set({ state: 'changed' })
    const now = Date.now()
    this.plan(Math.max(0, this.freeAt - now, Math.min(REST_MS, this.changedAt + LONGEST_MS - now)))
  }

  async now(): Promise<boolean> {
    await this.work.settled()
    if (this.running) await this.running
    if (['changed', 'failed'].includes(this.store.get().state)) await this.save()
    return ['saved', 'locked'].includes(this.store.get().state)
  }

  left(): void {
    if (Date.now() >= this.freeAt) void this.now()
  }

  pull(): void {
    if (this.running || !['saved', 'locked'].includes(this.store.get().state)) return
    this.line(async () => void (await this.work.newer()))
  }

  private async upload(whole: boolean): Promise<{ upload: string; kept: number | null }> {
    const { bytes, kept } = await this.work.content(whole)
    this.size = kept + bytes.byteLength
    return { upload: await this.sent(this.work.name, bytes), kept: kept || null }
  }

  async copy(failed: Told): Promise<void> {
    try {
      this.surface.send('copy', { uploads: [(await this.upload(true)).upload] })
    } catch (cause) {
      failed(cause)
    }
  }

  async give(file: Made): Promise<void> {
    this.made.set({ waiting: null, given: null })
    await this.surface.download(file.name, new Blob([file.bytes])).then(
      () => this.made.set({ given: file.name }),
      () => this.made.set({ waiting: file }),
    )
  }

  async export(files: readonly Made[], failed: Told): Promise<void> {
    const [only] = files
    if (only && files.length === 1 && this.made.get().here) return this.give(only)
    return this.keep(files, failed)
  }

  async keep(files: readonly Made[], failed: Told): Promise<void> {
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
    return this.surface.upload(name, new Blob([bytes]))
  }

  private plan(wait: number): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.save(), wait)
  }

  private save(): Promise<void> {
    return this.line(() => this.run())
  }

  private line(work: () => Promise<void>): Promise<void> {
    const next = (this.running ?? Promise.resolve()).then(work).finally(() => {
      if (this.running === next) this.running = null
    })
    this.running = next
    return next
  }

  private async together(): Promise<Answer> {
    for (let tries = 1; ; tries += 1) {
      const answer = await this.send()
      if (answer.outcome !== 'conflict' || tries === TRIES || !(await this.work.newer())) return answer
    }
  }

  private async run(): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.again = false
    this.store.set({ state: 'saving' })
    const began = Date.now()
    const { outcome, version } = await this.together()
    this.freeAt = this.nextAfter(began)
    if (outcome === 'saved') {
      this.work.kept(version ?? this.work.version())
      this.store.set({ state: 'saved' })
      if (this.again) this.changed()
      return
    }
    if (OVER.includes(outcome)) return this.store.set({ state: outcome as SaveState })
    this.store.set({ state: 'failed' })
    this.plan(AGAIN_MS)
  }

  private nextAfter(began: number): number {
    const now = Date.now()
    const slow = Math.min(began + SHARE * (now - began), now + LONGEST_PAUSE_MS)
    return Math.max(slow, now + Math.max(SHORTEST_PAUSE_MS, (this.size / BYTES_A_SECOND) * 1000))
  }

  private async send(): Promise<Answer> {
    const answer = await this.sending(false)
    return answer.outcome === 'whole' ? this.sending(true) : answer
  }

  private async sending(whole: boolean): Promise<Answer> {
    try {
      const { upload, kept } = await this.upload(whole)
      return await new Promise<Answer>((resolve) => {
        this.answer = resolve
        this.surface.send('save', { uploads: [upload], version: this.work.version(), kept } satisfies Json)
      })
    } catch {
      return FAILED
    }
  }
}
