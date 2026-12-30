import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { isRecord } from '../model/check.ts'

export type Opened = { file: string; name: string; version: string; writable: boolean; person: string; me: string; pictures: string[]; template: string | null }
export type Area = SurfaceArea<Opened>
export type Paged = Pick<Page, 'ask' | 'file'> & { readonly area: Pick<Area, 'data' | 'files' | 'upload'> }
type Waiting = { readonly id: string; readonly done: (answer: Record<string, unknown> | null) => void }

const LATEST_MS = 60_000
const LONGEST_CHOICE_MS = 3_600_000
const TYPES: Record<string, string> = { png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp', gif: 'image/gif', svg: 'image/svg+xml', avif: 'image/avif', bmp: 'image/bmp' }

export class Page {
  private waiting: Waiting[] = []
  private count = 0

  constructor(readonly area: Area) {
    area.onMessage(({ type, data }) => {
      if (type === 'answer' && isRecord(data)) this.answered(String(data.id), isRecord(data.answer) ? data.answer : null)
    })
  }

  ask(what: string, data: { [key: string]: Json } = {}, latest = LATEST_MS): Promise<Record<string, unknown> | null> {
    this.count += 1
    const id = `q${this.count}`
    return new Promise((resolve) => {
      const timer = setTimeout(() => this.answered(id, null), latest)
      const done = (answer: Record<string, unknown> | null): void => {
        clearTimeout(timer)
        resolve(answer)
      }
      this.waiting.push({ id, done })
      this.area.send(what, { ...data, id })
    })
  }

  private answered(id: string, answer: Record<string, unknown> | null): void {
    const found = this.waiting.find((one) => one.id === id)
    this.waiting = this.waiting.filter((one) => one !== found)
    found?.done(answer)
  }

  async picked(): Promise<File | null> {
    const answer = await this.ask('pick', {}, LONGEST_CHOICE_MS)
    if (typeof answer?.key !== 'string' || typeof answer.name !== 'string') return null
    const bytes = await this.file(answer.key)
    const ending = answer.name.split('.').at(-1)?.toLowerCase() ?? ''
    return bytes && new File([bytes], answer.name, { type: TYPES[ending] ?? '' })
  }

  async file(name: string, most = 5000): Promise<ArrayBuffer | null> {
    if (!this.area.files.includes(name)) {
      await new Promise<void>((resolve) => {
        const timer = setTimeout(finish, most)
        const stop = this.area.onFiles((files) => files.includes(name) && finish())
        function finish(): void {
          clearTimeout(timer)
          stop()
          resolve()
        }
      })
    }
    return this.area.files.includes(name) ? this.area.read(name).catch(() => null) : null
  }
}
