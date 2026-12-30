import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { isRecord } from '../model/check.ts'

export type Opened = { file: string; name: string; version: string; writable: boolean; person: string; me: string; pictures: string[] }
export type Area = SurfaceArea<Opened>
type Waiting = { readonly id: string; readonly done: (answer: Record<string, unknown> | null) => void }

const LATEST_MS = 60_000

export class Page {
  private waiting: Waiting[] = []
  private count = 0

  constructor(readonly area: Area) {
    area.onMessage(({ type, data }) => {
      if (type === 'answer' && isRecord(data)) this.answered(String(data.id), isRecord(data.answer) ? data.answer : null)
    })
  }

  ask(what: string, data: { [key: string]: Json } = {}): Promise<Record<string, unknown> | null> {
    this.count += 1
    const id = `q${this.count}`
    return new Promise((resolve) => {
      const timer = setTimeout(() => this.answered(id, null), LATEST_MS)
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
