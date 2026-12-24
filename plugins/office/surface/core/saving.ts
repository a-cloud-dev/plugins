import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { copiedAs, type Loss } from './keeping.ts'
import { Store } from './store.ts'

export type SaveState = 'saved' | 'changed' | 'saving' | 'conflict' | 'failed' | 'locked' | 'held'
type Kept = { state: SaveState; edited: boolean; losses: readonly Loss[] | null }

type Bytes = Uint8Array<ArrayBuffer>
type Work = { name: string; bytes: (name: string) => Promise<Bytes>; losses: () => Promise<readonly Loss[] | null>; settled: () => Promise<unknown> }

const REST_MS = 1500
const LONGEST_MS = 10_000
const AGAIN_MS = 15_000

export class Saving {
  readonly store: Store<Kept>
  private changedAt = 0
  private timer: ReturnType<typeof setTimeout> | null = null
  private again = false
  private running: Promise<void> | null = null
  private checked: Promise<void> | null = null
  private answer: ((outcome: string) => void) | null = null

  constructor(
    private surface: Pick<SurfaceArea, 'send' | 'upload' | 'onMessage' | 'read' | 'download'>,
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
    this.plan(Math.min(REST_MS, Math.max(0, this.changedAt + LONGEST_MS - Date.now())))
  }

  async now(): Promise<void> {
    await this.work.settled()
    await this.running
    if (this.store.get().state === 'changed' || this.store.get().state === 'failed') await this.save()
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

  async export(extension: string, bytes: () => Promise<Bytes>, part?: string): Promise<void> {
    const name = this.stem(part)
    const upload = await this.surface.upload(`${name}.${extension}`, new Blob([await bytes()]))
    this.surface.send('export', { upload, extension, ...(part ? { name } : {}) })
  }

  async device(extension: string, bytes: () => Promise<Bytes>, part?: string): Promise<(() => Promise<void>) | null> {
    const untouched = !part && !this.store.get().edited && this.work.name.endsWith(`.${extension}`)
    const blob = new Blob([untouched ? await this.surface.read('content') : await bytes()])
    const give = () => this.surface.download(`${this.stem(part)}.${extension}`, blob)
    return give().then(
      () => null,
      () => give,
    )
  }

  async made(part: string, extension: string, bytes: Bytes): Promise<void> {
    const name = this.stem(part)
    const upload = await this.surface.upload(`${name}.${extension}`, new Blob([bytes]))
    await this.now()
    const opens = extension === 'docx' && ['saved', 'locked'].includes(this.store.get().state)
    this.surface.send(opens ? 'copy' : 'export', { upload, extension, name })
  }

  private stem(part?: string): string {
    const stem = this.work.name.replace(/\.[^.]*$/, '')
    return part ? `${stem} – ${part}` : stem
  }

  private plan(wait: number): void {
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => void this.save(), wait)
  }

  private save(): Promise<void> {
    this.running = this.write()
    return this.running
  }

  private async write(): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.again = false
    await this.check()
    if (this.store.get().state === 'held') return
    this.store.set({ state: 'saving' })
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
