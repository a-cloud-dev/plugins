import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { copiedAs, type Loss } from './keeping.ts'
import { turned, type Relocked, type Turn } from './relock.ts'
import type { Bytes, Kept } from './roles.ts'
import { Store } from './store.ts'

type SaveState = 'saved' | 'changed' | 'saving' | 'conflict' | 'failed' | 'locked' | 'held' | 'gone'
type Shown = { state: SaveState; edited: boolean; losses: readonly Loss[] | null; waiting: boolean; half: boolean; cut: boolean; renewing: boolean }

type Work = { name: string; bytes: (name: string) => Promise<Bytes>; losses: () => Promise<readonly Loss[] | null>; settled: () => Promise<unknown> }

const REST_MS = 500
const LONGEST_MS = 3000
const SHARE = 5
const LONGEST_PAUSE_MS = 30_000
const AGAIN_MS = 15_000

export class Saving {
  readonly store: Store<Shown>
  live: { readonly on: boolean; readonly parting: unknown; save: () => Promise<string>; relock: (set: Turn, back: Turn) => Promise<Relocked>; outside: (version: string) => void } | null = null
  joining: Promise<void> = Promise.resolve()
  onStuck: () => void = () => undefined
  private changedAt = 0
  private typed = 0
  private freeAt = 0
  private timer: ReturnType<typeof setTimeout> | null = null
  private again = false
  private running: Promise<void> | null = null
  private checked: Promise<void> | null = null
  private answer: ((kept: Kept) => void) | null = null

  constructor(
    private surface: Pick<SurfaceArea, 'send' | 'upload' | 'onMessage' | 'read' | 'download'>,
    private work: Work,
    writable: boolean,
  ) {
    this.store = new Store({ state: writable ? 'saved' : 'locked', edited: false, losses: [], waiting: false, half: false, cut: false, renewing: false })
    surface.onMessage(({ type, data }) => {
      if (type === 'saved') this.answer?.(data as Kept)
    })
  }

  changed(): void {
    const { state } = this.store.get()
    this.store.set({ edited: true })
    if (state === 'locked' || ['conflict', 'held', 'gone', 'failed'].includes(state)) return
    if (state === 'saving') return void (this.again = true)
    if (state === 'saved') this.changedAt = Date.now()
    this.store.set({ state: 'changed' })
    const now = Date.now()
    this.plan(Math.max(0, this.freeAt - now, Math.min(REST_MS, this.changedAt + LONGEST_MS - now)))
  }

  written(): void {
    this.typed += 1
    this.store.set({ waiting: true })
    this.changed()
  }

  sending(): () => void {
    const { typed } = this
    return () => {
      if (typed === this.typed) this.store.set({ waiting: false })
    }
  }

  half(isHalf: boolean): void {
    if (isHalf !== this.store.get().half) this.store.set({ half: isHalf })
  }

  cut(isCut: boolean): void {
    this.store.set({ cut: isCut })
    this.freeAt = 0
    if (!isCut && this.store.get().state === 'failed') this.plan(0)
  }

  get shown(): SaveState | 'offline' {
    const { state, cut } = this.store.get()
    return cut && ['changed', 'saving', 'failed'].includes(state) ? 'offline' : state
  }

  get unsaved(): boolean {
    const { state, edited, waiting, half } = this.store.get()
    if (half) return true
    if (state === 'gone') return waiting
    if (this.live?.on && state !== 'conflict' && state !== 'held') return waiting
    return edited && state !== 'saved' && state !== 'locked'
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

  close(): void {
    if (this.timer) clearTimeout(this.timer)
    this.store.set({ waiting: this.unsaved, state: 'gone' })
  }

  async relock(set: Turn, back: Turn): Promise<Relocked> {
    const isCalm = await this.now()
      .then(() => this.check())
      .then(
        () => true,
        () => false,
      )
    if (!isCalm || this.store.get().state !== 'saved') return 'failed'
    const done = (await this.live?.relock(set, back)) ?? 'off'
    if (done === 'stuck') return this.stuck()
    if (done !== 'off') return done
    const work = this.alone(set, back)
    this.running = work.then(() => undefined)
    return work
  }

  private async alone(set: Turn, back: Turn): Promise<Relocked> {
    this.store.set({ state: 'saving' })
    this.again = false
    const { outcome } = await turned({ set, back, bytes: () => this.work.bytes(this.work.name), store: (bytes) => this.put(bytes) })
    if (outcome === 'stuck') return this.stuck()
    if (outcome === 'gone') this.close()
    else this.store.set({ state: outcome === 'conflict' ? 'conflict' : 'saved' })
    if (this.again) this.changed()
    return outcome === 'saved' ? 'saved' : 'failed'
  }

  private stuck(): Relocked {
    this.clash()
    this.onStuck()
    return 'failed'
  }

  clash(): void {
    if (this.timer) clearTimeout(this.timer)
    this.store.set({ state: 'conflict' })
  }

  async put(bytes: Bytes, version: string | null = null): Promise<Kept> {
    try {
      const upload = await this.surface.upload(this.work.name, new Blob([bytes]))
      return await new Promise<Kept>((resolve) => {
        this.answer = resolve
        this.surface.send('save', { upload, version } satisfies Json)
      })
    } catch {
      return { outcome: 'failed', version: null }
    }
  }

  async copy(): Promise<void> {
    if (this.store.get().state === 'gone') return void (await this.rescue())
    const extension = copiedAs(this.work.name)
    const name = extension ? `${this.stem()}.${extension}` : this.work.name
    this.surface.send('copy', { upload: await this.upload(name), extension })
  }

  rescue(): Promise<(() => Promise<void>) | null> {
    return this.device(this.work.name.split('.').pop() ?? '', () => this.work.bytes(this.work.name))
  }

  async export(extension: string, bytes: () => Promise<Bytes>, part?: string): Promise<void> {
    if (this.store.get().state === 'gone') return void (await this.device(extension, bytes, part))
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
    if (['held', 'gone', 'conflict'].includes(this.store.get().state)) return
    this.store.set({ state: 'saving' })
    await this.joining
    if (this.store.get().state === 'gone') return
    const began = Date.now()
    const outcome = await this.send()
    if (!this.store.get().cut) this.freeAt = Math.min(began + SHARE * (Date.now() - began), Date.now() + LONGEST_PAUSE_MS)
    if (this.store.get().state === 'gone') return
    if (outcome === 'gone') return this.close()
    if (outcome === 'saved') {
      this.store.set({ state: 'saved' })
      if (this.again) this.changed()
      return
    }
    this.store.set({ state: outcome === 'conflict' ? 'conflict' : 'failed' })
    if (outcome !== 'conflict') this.plan(AGAIN_MS)
  }

  private async send(): Promise<string> {
    if (this.live?.on || this.live?.parting) {
      const outcome = await this.live.save()
      if (outcome !== 'off') return outcome
    }
    if (this.store.get().state === 'conflict') return 'conflict'
    return (await this.put(await this.work.bytes(this.work.name))).outcome
  }
}
