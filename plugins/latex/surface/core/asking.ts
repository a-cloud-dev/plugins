import type { Json } from '@a-cloud/ui/protocol'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { isRecord, text } from './fields.ts'

export type Answered = { done: boolean; data: unknown }

export class Asking {
  private readonly surface: SurfaceArea
  private readonly waiting = new Map<string, (answer: Answered) => void>()

  constructor(surface: SurfaceArea) {
    this.surface = surface
    surface.onMessage(({ type, data }) => {
      if (type === 'answer' && isRecord(data)) this.answered(text(data.key), { done: data.done === true, data: data.data })
    })
  }

  private answered(key: string, answer: Answered): void {
    this.waiting.get(key)?.(answer)
    this.waiting.delete(key)
  }

  ask(type: string, wish: Record<string, Json>): Promise<Answered> {
    const key = crypto.randomUUID()
    return new Promise((resolve) => {
      this.waiting.set(key, resolve)
      this.surface.send(type, { ...wish, key })
    })
  }
}
